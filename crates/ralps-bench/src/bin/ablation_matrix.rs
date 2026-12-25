//! Runs the matched ablations of P11.3 (BENCHMARKS.md): one recursion with five grids of the same number of cells,
//! beside the standard sort and the sequential recursion of RALPS, on one thread.
//!
//! Usage: `ablation_matrix OUTPUT [KEYS...]`
//!
//! The grids are the union grid, recursive linear splitting with local bounds, the geometric grid, sampled
//! splitters and the prefix grid, which is the floating-point prefix grid on f64 keys. The inputs are the thirteen of
//! `scaling_matrix`, for u64 and f64 keys. The sizes default to 1,000,000 keys. An input whose estimated need leaves
//! less than 3 GiB to the system does not run and is recorded as not run.
//!
//! The file OUTPUT must not exist. It receives one JSON object per line: the environment, then for each input either
//! a line that says why it did not run, or the processor time that other programs used and one line per sorter with
//! its manifest, its recursion and every measured time. A summary is printed as Markdown. The program exits with
//! status 1 when a measurement fails, after it has measured the other inputs.

use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::process::ExitCode;
use std::thread;

use ralps_bench::{
    available_bytes, host_bytes_per_key_byte, host_run_fits, matrix_distributions, quartiles,
    speedup, time_ablation, AblationSorter, Distribution, GeneratedKey, GridVariant, InputSpec,
    NotRun, Order,
};
use ralps_core::{BlockSettings, SortKey};

mod common;

use common::{environment, settings, ProcessorTime, REPETITIONS, SEED, WARMUPS};

const USAGE: &str = "usage: ablation_matrix OUTPUT [KEYS...]";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("ablation_matrix: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The 13 inputs of `scaling_matrix`: the distributions in generated order, then sorted and reverse uniform keys.
fn matrix_inputs<K: GeneratedKey>(
    low: K,
    high: K,
    large: K,
) -> Vec<(&'static str, Distribution<K>, Order)> {
    let mut inputs: Vec<_> = matrix_distributions(low, high, large)
        .into_iter()
        .map(|(name, distribution)| (name, distribution, Order::Generated))
        .collect();
    let uniform = || Distribution::Uniform { low, high };
    inputs.push(("sorted", uniform(), Order::Ascending));
    inputs.push(("reverse", uniform(), Order::Descending));
    inputs
}

fn not_run_line(key: &str, name: &str, count: usize, reason: NotRun) -> String {
    let reason = match reason {
        NotRun::Memory { needed, available } => {
            format!("{{\"memory\":{{\"needed_bytes\":{needed},\"available_bytes\":{available}}}}}")
        }
        NotRun::MemoryUnknown => "\"memory unknown\"".to_string(),
    };
    format!("{{\"key\":\"{key}\",\"input\":\"{name}\",\"count\":{count},\"not_run\":{reason}}}")
}

struct Matrix<'a> {
    file: File,
    settings: &'a BlockSettings,
    sorters: Vec<AblationSorter>,
    per_key_byte: u64,
    failures: usize,
}

impl Matrix<'_> {
    fn key_type<K: GeneratedKey + SortKey>(
        &mut self,
        key: &str,
        sizes: &[usize],
        (low, high, large): (K, K, K),
    ) -> Result<(), Box<dyn Error>> {
        for &count in sizes {
            for (name, distribution, order) in matrix_inputs(low, high, large) {
                let available = fs::read_to_string("/proc/meminfo")
                    .ok()
                    .and_then(|text| available_bytes(&text));
                let key_bytes = std::mem::size_of::<K>();
                if let Err(reason) = host_run_fits(available, count, key_bytes, self.per_key_byte) {
                    writeln!(self.file, "{}", not_run_line(key, name, count, reason))?;
                    eprintln!("{key} {name}, {count} keys: not run, {reason:?}");
                    println!("| {key} | {name} | {count} | all | NOT RUN | | | | | | |");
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
                let measured = time_ablation(
                    input.keys(),
                    self.settings,
                    &self.sorters,
                    WARMUPS,
                    REPETITIONS,
                    SEED,
                );
                let load = ProcessorTime::others_since(start);
                let results = match measured {
                    Ok(results) => results,
                    Err(error) => {
                        self.failures += 1;
                        writeln!(
                            self.file,
                            "{{\"key\":\"{key}\",\"input\":\"{name}\",\"manifest\":{},\"error\":{:?}}}",
                            input.manifest_line(),
                            error.to_string(),
                        )?;
                        eprintln!("{key} {name}, {count} keys: FAILED, {error}");
                        println!("| {key} | {name} | {count} | all | FAILED | | | | | | |");
                        continue;
                    }
                };
                writeln!(
                    self.file,
                    "{{\"key\":\"{key}\",\"input\":\"{name}\",\"count\":{count},\"other_programs_percent\":{load}}}"
                )?;
                eprintln!("{key} {name}, {count} keys: other programs used {load}% of the machine");
                let median = |name: &str| {
                    let result = results.iter().find(|result| result.sorter_name == name)?;
                    quartiles(&result.elapsed_ns).map(|quartiles| quartiles[1])
                };
                let reference = median("std").unwrap_or(f64::NAN);
                let union = median("union").unwrap_or(f64::NAN);
                let ratio = |value: Option<f64>| {
                    value.map_or("n/a".to_string(), |value| format!("{value:.2}"))
                };
                for result in &results {
                    let recursion = match (&result.stats, result.ralps_splits) {
                        (Some(stats), _) => format!(
                            "{{\"splits\":{},\"leaves\":{},\"depth\":{},\"largest_sorted_leaf\":{},\"stalled\":{},\
                             \"cells\":{},\"union_cells\":{},\"moved_keys\":{}}}",
                            stats.splits,
                            stats.leaves,
                            stats.depth,
                            stats.largest_sorted_leaf,
                            stats.stalled,
                            stats.cells,
                            stats.union_cells,
                            stats.moved_keys,
                        ),
                        (None, Some(splits)) => format!("{{\"splits\":{splits}}}"),
                        (None, None) => "null".to_string(),
                    };
                    writeln!(
                        self.file,
                        "{{\"key\":\"{key}\",\"input\":\"{name}\",\"manifest\":{},\"sorter\":\"{}\",\
                         \"recursion\":{recursion},\"valid\":true,\"elapsed_ns\":{:?}}}",
                        input.manifest_line(),
                        result.sorter_name,
                        result.elapsed_ns,
                    )?;
                    let [low, middle, high] =
                        quartiles(&result.elapsed_ns).ok_or("no repetition")?;
                    let (splits, depth, largest, cells) = match (&result.stats, result.ralps_splits)
                    {
                        (Some(stats), _) => (
                            stats.splits.to_string(),
                            stats.depth.to_string(),
                            stats.largest_sorted_leaf.to_string(),
                            ratio(speedup(stats.cells as f64, stats.union_cells as f64)),
                        ),
                        (None, Some(splits)) => (
                            splits.to_string(),
                            String::new(),
                            String::new(),
                            String::new(),
                        ),
                        (None, None) => Default::default(),
                    };
                    println!(
                        "| {key} | {name} | {count} | {} | {:.3} | {:.3} | {} | {} | {splits} | {depth} | {largest} \
                         | {cells} |",
                        result.sorter_name,
                        middle / 1e6,
                        (high - low) / 1e6,
                        ratio(speedup(reference, middle)),
                        ratio(speedup(union, middle)),
                    );
                }
            }
        }
        Ok(())
    }
}

fn run() -> Result<ExitCode, Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let path = arguments.next().ok_or(USAGE)?;
    let mut sizes = arguments
        .map(|size| size.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    if sizes.is_empty() {
        sizes = vec![1_000_000];
    }
    let processors = thread::available_parallelism()?;
    let settings = settings(processors)?;
    let mut sorters = vec![AblationSorter::Reference, AblationSorter::Ralps];
    sorters.extend(GridVariant::ALL.map(AblationSorter::Grid));

    // `create_new` never replaces earlier results.
    let mut file = File::create_new(&path)?;
    writeln!(file, "{}", environment(&settings, processors))?;
    let arenas = std::env::var("MALLOC_ARENA_MAX").ok();
    let per_key_byte = host_bytes_per_key_byte(arenas.as_deref());
    writeln!(
        file,
        "{{\"malloc_arena_max\":{},\"host_bytes_per_key_byte\":{per_key_byte}}}",
        arenas.map_or("null".to_string(), |value| format!("{value:?}")),
    )?;
    println!(
        "| Key | Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over union | Splits | Depth \
         | Largest sorted leaf | Cells / union cells |"
    );
    println!("|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|");
    let mut matrix = Matrix {
        file,
        settings: &settings,
        sorters,
        per_key_byte,
        failures: 0,
    };
    matrix.key_type("u64", &sizes, (0_u64, u64::MAX, 1_000_000))?;
    matrix.key_type("f64", &sizes, (f64::MIN, f64::MAX, 1e6))?;
    if matrix.failures > 0 {
        eprintln!("ablation_matrix: {} measurements failed", matrix.failures);
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}
