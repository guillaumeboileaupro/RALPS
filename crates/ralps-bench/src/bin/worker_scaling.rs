//! Measures how the parallel recursion scales with the number of workers (BENCHMARKS.md).
//!
//! Usage: `worker_scaling OUTPUT [KEYS]...`
//!
//! The file OUTPUT must not exist. It receives one JSON object per line: the environment first, then one
//! line per input and sorter with every measured time, and lines with the passes of the first split and the
//! processor time that other programs used. A summary is printed as a Markdown table.

use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::num::NonZeroUsize;
use std::thread;

use ralps_bench::{measure, quartiles, time_root_split, InputSpec, Sorter};

mod common;

use common::{environment, inputs, settings, ProcessorTime, REPETITIONS, SEED, WARMUPS};

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let path = arguments
        .next()
        .ok_or("usage: worker_scaling OUTPUT [KEYS]...")?;
    let mut sizes = arguments
        .map(|size| size.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    if sizes.is_empty() {
        sizes = vec![1_000_000, 10_000_000];
    }
    let processors = thread::available_parallelism()?;
    let settings = settings(processors)?;
    let mut sorters = vec![Sorter::Reference, Sorter::Sequential];
    let counts = [1, 2, 4, 6, 8, 12, 16, 32, 64]
        .into_iter()
        .filter_map(NonZeroUsize::new);
    sorters.extend(
        counts
            .filter(|&count| count <= processors)
            .map(Sorter::Parallel),
    );

    // `create_new` never replaces earlier results.
    let mut file = File::create_new(&path)?;
    writeln!(file, "{}", environment(&settings, processors))?;
    println!(
        "| Input | Keys | Sorter | Median ms | IQR ms | Speedup over 1 worker | Speedup over std |"
    );
    println!("|---|---:|---|---:|---:|---:|---:|");
    for &count in &sizes {
        for (name, distribution, order) in inputs() {
            let input = InputSpec {
                distribution,
                order,
                count,
                seed: SEED,
            }
            .build()?;
            let start = ProcessorTime::now();
            let results = measure(
                input.keys(),
                &settings,
                &sorters,
                WARMUPS,
                REPETITIONS,
                SEED,
            )?;
            for _ in 0..REPETITIONS {
                let split = time_root_split(input.keys(), &settings)?;
                writeln!(
                    file,
                    "{{\"input\":\"{name}\",\"count\":{count},\"root_split\":{{\"total_ns\":{},\
                     \"bounds_ns\":{},\"count_ns\":{},\"count_passes\":{},\"scatter_ns\":{}}}}}",
                    split.total_ns,
                    split.bounds_ns,
                    split.count_ns,
                    split.count_passes,
                    split.scatter_ns,
                )?;
            }
            let load = ProcessorTime::others_since(start);
            writeln!(
                file,
                "{{\"input\":\"{name}\",\"count\":{count},\"other_programs_percent\":{load}}}"
            )?;
            eprintln!("{name}, {count} keys: other programs used {load}% of the machine");
            let median = |sorter: Sorter| {
                let result = results.iter().find(|result| result.sorter == sorter)?;
                quartiles(&result.elapsed_ns).map(|quartiles| quartiles[1])
            };
            let one_worker = median(Sorter::Parallel(NonZeroUsize::MIN)).unwrap_or(f64::NAN);
            let reference = median(Sorter::Reference).unwrap_or(f64::NAN);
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
                println!(
                    "| {name} | {count} | {} | {:.2} | {:.2} | {:.2} | {:.2} |",
                    result.sorter,
                    middle / 1e6,
                    (high - low) / 1e6,
                    one_worker / middle,
                    reference / middle,
                );
            }
        }
    }
    Ok(())
}
