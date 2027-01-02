//! Runs the distribution and scaling matrix of P11.2 (BENCHMARKS.md): the time of `std`, the sequential recursion
//! and the parallel recursion with 1, 2, 4, 8 and all the logical processors, on 13 inputs of u64 keys and sizes by
//! powers of ten.
//!
//! Usage: `scaling_matrix [--max-other-load P] [--rayon] [--samplesort] [--remedies] [--detect-presorted]
//! [--standard-max-keys N] OUTPUT [KEYS...]`
//!
//! `--max-other-load P` measures an input again when other programs used more than P % of the machine during its
//! measurement, up to `LOAD_ATTEMPTS` times; each discarded attempt is a line with `discarded_attempt`, and an input
//! that stays above P is a line with `disturbed` and no timing (P14.3). A failed measurement is reported as a failure,
//! whatever the load, and never measured again.
//! `--rayon` adds `par_sort_unstable_by` of Rayon with the same numbers of workers after the other sorters, as the
//! parallel standard sort (P13.6), and a column with the speedup of each parallel recursion over Rayon with as many
//! workers.
//! `--samplesort` adds the samplesort of `ralps-cpu` with the same numbers of workers after them (P14.3); with
//! `--rayon` it gets its speedup over Rayon with as many workers too.
//! `--remedies` turns on the remedies of P13.1 and P13.2 together, with the measured size of P13.2 (P13.5).
//! With `--detect-presorted`, every recursion first checks whether its block is already in order (P13.1). With
//! `--standard-max-keys N`, every recursion sorts a block of at most N keys with the standard sort (P13.2). The
//! settings are recorded in the environment line, with the other settings.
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
    available_bytes, host_bytes_per_key_byte, host_run_fits, measure, quartiles, speedup,
    InputSpec, NotRun, Sorter,
};

mod common;

use common::{
    environment, load_decision, matrix_inputs, matrix_sorters, max_other_load, settings,
    with_remedies, LoadDecision, ProcessorTime, REPETITIONS, SEED, WARMUPS,
};

const USAGE: &str =
    "usage: scaling_matrix [--max-other-load P] [--rayon] [--samplesort] [--remedies] [--detect-presorted] \
                     [--standard-max-keys N] OUTPUT [KEYS...]";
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

/// The empty last cell of a row when the table has the column of Rayon.
fn rayon_cell(rayon: bool) -> &'static str {
    if rayon {
        " |"
    } else {
        ""
    }
}

fn run() -> Result<ExitCode, Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1).peekable();
    let max_load = max_other_load(&mut arguments)?;
    let rayon = arguments
        .next_if(|argument| argument == "--rayon")
        .is_some();
    let samplesort = arguments
        .next_if(|argument| argument == "--samplesort")
        .is_some();
    let remedies = arguments
        .next_if(|argument| argument == "--remedies")
        .is_some();
    let detect_presorted = arguments
        .next_if(|argument| argument == "--detect-presorted")
        .is_some();
    let standard_max_keys = match arguments.next_if(|argument| argument == "--standard-max-keys") {
        Some(_) => arguments.next().ok_or(USAGE)?.parse::<usize>()?,
        None => 0,
    };
    let path = arguments.next().ok_or(USAGE)?;
    let mut sizes = arguments
        .map(|size| size.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    if sizes.is_empty() {
        sizes = SIZES.to_vec();
    }
    let processors = thread::available_parallelism()?;
    let mut settings = settings(processors)?;
    settings.detect_presorted = detect_presorted;
    settings.standard_max_keys = standard_max_keys;
    if remedies {
        settings = with_remedies(settings);
    }
    let sorters = matrix_sorters(processors, rayon, samplesort);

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
    let (rayon_head, rayon_rule) = if rayon {
        (" Speedup over Rayon |", "---:|")
    } else {
        ("", "")
    };
    println!(
        "| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over 1 worker |{rayon_head}"
    );
    println!("|---|---:|---|---:|---:|---:|---:|{rayon_rule}");
    let mut failures = 0_usize;
    let mut disturbed = 0_usize;
    for &count in &sizes {
        for (name, distribution, order) in matrix_inputs(0_u64, u64::MAX, 1_000_000) {
            if let Err(reason) = host_run_fits(available_memory(), count, KEY_BYTES, per_key_byte) {
                writeln!(file, "{}", not_run_line(name, count, reason))?;
                eprintln!("{name}, {count} keys: not run, {reason:?}");
                println!(
                    "| {name} | {count} | all | NOT RUN | | | |{}",
                    rayon_cell(rayon)
                );
                continue;
            }
            let input = InputSpec {
                distribution,
                order,
                count,
                seed: SEED,
            }
            .build()?;
            let mut attempt = 1;
            let (measured, load) = loop {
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
                if load_decision(measured.is_ok(), attempt, &load, max_load) == LoadDecision::Retry
                {
                    writeln!(
                        file,
                        "{{\"input\":\"{name}\",\"count\":{count},\"discarded_attempt\":{attempt},\
                         \"other_programs_percent\":{load}}}"
                    )?;
                    eprintln!("{name}, {count} keys: attempt {attempt} discarded, other programs used {load}%");
                    attempt += 1;
                    continue;
                }
                break (measured, load);
            };
            if load_decision(measured.is_ok(), attempt, &load, max_load) == LoadDecision::Disturbed
            {
                disturbed += 1;
                writeln!(
                    file,
                    "{{\"input\":\"{name}\",\"count\":{count},\"disturbed\":{{\"attempts\":{attempt},\
                     \"other_programs_percent\":{load}}}}}"
                )?;
                eprintln!("{name}, {count} keys: disturbed, other programs used {load}% in attempt {attempt}");
                println!(
                    "| {name} | {count} | all | DISTURBED | | | |{}",
                    rayon_cell(rayon)
                );
                continue;
            }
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
                    println!(
                        "| {name} | {count} | all | FAILED | | | |{}",
                        rayon_cell(rayon)
                    );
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
            let one_rayon = median(Sorter::Rayon(NonZeroUsize::MIN)).unwrap_or(f64::NAN);
            let one_sample = median(Sorter::Samplesort(NonZeroUsize::MIN)).unwrap_or(f64::NAN);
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
                    Sorter::Rayon(_) => ratio(speedup(one_rayon, middle)),
                    Sorter::Samplesort(_) => ratio(speedup(one_sample, middle)),
                    _ => String::new(),
                };
                let over_rayon = match (rayon, result.sorter) {
                    (false, _) => String::new(),
                    (true, Sorter::Parallel(workers) | Sorter::Samplesort(workers)) => {
                        let baseline = median(Sorter::Rayon(workers)).unwrap_or(f64::NAN);
                        format!(" {} |", ratio(speedup(baseline, middle)))
                    }
                    (true, _) => "  |".to_string(),
                };
                println!(
                    "| {name} | {count} | {} | {:.3} | {:.3} | {} | {over_one} |{over_rayon}",
                    result.sorter,
                    middle / 1e6,
                    (high - low) / 1e6,
                    ratio(speedup(reference, middle)),
                );
            }
        }
    }
    if disturbed > 0 {
        eprintln!("scaling_matrix: {disturbed} inputs disturbed, without timing");
    }
    if failures > 0 {
        eprintln!("scaling_matrix: {failures} measurements failed");
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}
