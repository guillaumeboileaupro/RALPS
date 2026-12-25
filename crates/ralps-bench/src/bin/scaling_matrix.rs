//! Runs the distribution and scaling matrix of P11.2 (BENCHMARKS.md): the time of `std`, the sequential recursion
//! and the parallel recursion with 1, 2, 4, 8 and all the logical processors, on 13 inputs of u64 keys and sizes by
//! powers of ten.
//!
//! Usage: `scaling_matrix OUTPUT [KEYS...]`
//!
//! The inputs are the eleven distributions of the correctness matrix in generated order, and uniform keys in
//! ascending and descending order. The sizes default to 1,000 to 100,000,000 keys. Before each input the program
//! reads the available memory; an input whose estimated need leaves less than 3 GiB to the system does not run and is
//! recorded as not run with the reason.
//!
//! The file OUTPUT must not exist. It receives one JSON object per line: the environment, then for each input either
//! a line that says why it did not run, or the processor time that other programs used and one line per sorter with
//! its manifest and every measured time. A summary is printed as Markdown. The program exits with status 1 when a
//! measurement fails, after it has measured the other inputs.

use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::num::NonZeroUsize;
use std::process::ExitCode;
use std::thread;

use ralps_bench::{
    available_bytes, host_bytes_per_key_byte, host_run_fits, matrix_distributions, matrix_workers,
    measure, quartiles, speedup, Distribution, InputSpec, NotRun, Order, Sorter,
};

mod common;

use common::{environment, settings, ProcessorTime, REPETITIONS, SEED, WARMUPS};

const USAGE: &str = "usage: scaling_matrix OUTPUT [KEYS...]";
const SIZES: [usize; 6] = [1_000, 10_000, 100_000, 1_000_000, 10_000_000, 100_000_000];
const KEY_BYTES: usize = std::mem::size_of::<u64>();

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("scaling_matrix: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The 13 inputs: the distributions in generated order, then sorted and reverse uniform keys.
fn matrix_inputs() -> Vec<(&'static str, Distribution<u64>, Order)> {
    let mut inputs: Vec<_> = matrix_distributions(0_u64, u64::MAX, 1_000_000)
        .into_iter()
        .map(|(name, distribution)| (name, distribution, Order::Generated))
        .collect();
    let uniform = || Distribution::Uniform {
        low: 0,
        high: u64::MAX,
    };
    inputs.push(("sorted", uniform(), Order::Ascending));
    inputs.push(("reverse", uniform(), Order::Descending));
    inputs
}

fn available_memory() -> Option<u64> {
    available_bytes(&fs::read_to_string("/proc/meminfo").ok()?)
}

fn not_run_line(name: &str, count: usize, reason: NotRun) -> String {
    let reason = match reason {
        NotRun::Memory { needed, available } => {
            format!("{{\"memory\":{{\"needed_bytes\":{needed},\"available_bytes\":{available}}}}}")
        }
        NotRun::MemoryUnknown => "\"memory unknown\"".to_string(),
    };
    format!("{{\"input\":\"{name}\",\"count\":{count},\"not_run\":{reason}}}")
}

fn run() -> Result<ExitCode, Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let path = arguments.next().ok_or(USAGE)?;
    let mut sizes = arguments
        .map(|size| size.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    if sizes.is_empty() {
        sizes = SIZES.to_vec();
    }
    let processors = thread::available_parallelism()?;
    let settings = settings(processors)?;
    let mut sorters = vec![Sorter::Reference, Sorter::Sequential];
    sorters.extend(matrix_workers(processors).into_iter().map(Sorter::Parallel));

    // `create_new` never replaces earlier results.
    let mut file = File::create_new(&path)?;
    writeln!(file, "{}", environment(&settings, processors))?;
    // The arenas of glibc change the memory that a measurement keeps, so the estimate depends on them.
    let arenas = std::env::var("MALLOC_ARENA_MAX").ok();
    let per_key_byte = host_bytes_per_key_byte(arenas.as_deref());
    writeln!(
        file,
        "{{\"malloc_arena_max\":{},\"host_bytes_per_key_byte\":{per_key_byte}}}",
        arenas.map_or("null".to_string(), |value| format!("{value:?}")),
    )?;
    println!(
        "| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over 1 worker |"
    );
    println!("|---|---:|---|---:|---:|---:|---:|");
    let mut failures = 0_usize;
    for &count in &sizes {
        for (name, distribution, order) in matrix_inputs() {
            if let Err(reason) = host_run_fits(available_memory(), count, KEY_BYTES, per_key_byte) {
                writeln!(file, "{}", not_run_line(name, count, reason))?;
                eprintln!("{name}, {count} keys: not run, {reason:?}");
                println!("| {name} | {count} | all | NOT RUN | | | |");
                continue;
            }
            let input = InputSpec {
                distribution,
                order,
                count,
                seed: SEED,
            }
            .build()?;
            let start = ProcessorTime::now();
            let measured = measure(
                input.keys(),
                &settings,
                &sorters,
                WARMUPS,
                REPETITIONS,
                SEED,
            );
            let load = ProcessorTime::others_since(start);
            let results = match measured {
                Ok(results) => results,
                Err(error) => {
                    failures += 1;
                    writeln!(
                        file,
                        "{{\"input\":\"{name}\",\"manifest\":{},\"error\":{:?}}}",
                        input.manifest_line(),
                        error.to_string(),
                    )?;
                    eprintln!("{name}, {count} keys: FAILED, {error}");
                    println!("| {name} | {count} | all | FAILED | | | |");
                    continue;
                }
            };
            writeln!(
                file,
                "{{\"input\":\"{name}\",\"count\":{count},\"other_programs_percent\":{load}}}"
            )?;
            eprintln!("{name}, {count} keys: other programs used {load}% of the machine");
            let median = |sorter: Sorter| {
                let result = results.iter().find(|result| result.sorter == sorter)?;
                quartiles(&result.elapsed_ns).map(|quartiles| quartiles[1])
            };
            let reference = median(Sorter::Reference).unwrap_or(f64::NAN);
            let one_worker = median(Sorter::Parallel(NonZeroUsize::MIN)).unwrap_or(f64::NAN);
            let ratio =
                |value: Option<f64>| value.map_or("n/a".to_string(), |value| format!("{value:.2}"));
            for result in &results {
                writeln!(
                    file,
                    "{{\"input\":\"{name}\",\"manifest\":{},\"sorter\":\"{}\",\"splits\":{},\
                     \"leaves\":{},\"largest_sorted_leaf\":{},\"valid\":true,\"elapsed_ns\":{:?}}}",
                    input.manifest_line(),
                    result.sorter,
                    result.splits,
                    result.leaves,
                    result.largest_sorted_leaf,
                    result.elapsed_ns,
                )?;
                let [low, middle, high] = quartiles(&result.elapsed_ns).ok_or("no repetition")?;
                let over_one = match result.sorter {
                    Sorter::Parallel(_) => ratio(speedup(one_worker, middle)),
                    _ => String::new(),
                };
                println!(
                    "| {name} | {count} | {} | {:.3} | {:.3} | {} | {over_one} |",
                    result.sorter,
                    middle / 1e6,
                    (high - low) / 1e6,
                    ratio(speedup(reference, middle)),
                );
            }
        }
    }
    if failures > 0 {
        eprintln!("scaling_matrix: {failures} measurements failed");
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}
