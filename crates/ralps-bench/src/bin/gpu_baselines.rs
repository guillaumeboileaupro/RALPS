//! Compares the GPU sort with the CPU backend and the standard sort on the same machine (P09.7, BENCHMARKS.md).
//!
//! Usage: `gpu_baselines [--allow-software] OUTPUT [KEYS]...`
//!
//! The file OUTPUT must not exist. It receives one JSON object per line: the environment and the adapter first, then
//! one line per input and sorter with every measured time. A summary is printed as a Markdown table.
//!
//! The CPU sorters are measured by `measure`, in a random order in each round. The GPU sort is then measured on the
//! same input: each repetition copies the input, sorts it with `device_sort` and compares the output with the
//! standard sort, so its time includes the conversions and the transfers to and from the device.
//!
//! The program exits with status 2, and measures nothing, when no hardware adapter has `SHADER_INT64` (unless
//! `--allow-software` is given) or when a size does not leave `GPU_RESERVE_BYTES` of memory to the system.

use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::process::ExitCode;
use std::thread;
use std::time::Instant;

use ralps_bench::{
    available_bytes, gpu_run_fits, measure, quartiles, InputSpec, Sorter, GPU_BYTES_PER_KEY,
    GPU_RESERVE_BYTES,
};
use ralps_core::reference_sort;
use ralps_gpu::{device_sort, open, vulkan_adapters, Requirement};

mod common;

use common::{environment, inputs, settings, ProcessorTime, REPETITIONS, SEED, WARMUPS};

const USAGE: &str = "usage: gpu_baselines [--allow-software] OUTPUT [KEYS]...";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("gpu_baselines: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<ExitCode, Box<dyn Error>> {
    let mut arguments: Vec<String> = std::env::args().skip(1).collect();
    let allow_software = arguments
        .first()
        .is_some_and(|first| first == "--allow-software");
    if allow_software {
        arguments.remove(0);
    }
    let mut arguments = arguments.into_iter();
    let path = arguments.next().ok_or(USAGE)?;
    let mut sizes = arguments
        .map(|size| size.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    if sizes.is_empty() {
        sizes = vec![1_000_000];
    }

    let meminfo = fs::read_to_string("/proc/meminfo")?;
    let available = available_bytes(&meminfo).ok_or("no MemAvailable in /proc/meminfo")?;
    if let Some(&size) = sizes.iter().find(|&&size| !gpu_run_fits(available, size)) {
        eprintln!(
            "NOT RUN: {size} keys need about {} MiB plus a reserve of {} MiB, and {} MiB are available",
            (size as u64 * GPU_BYTES_PER_KEY) >> 20,
            GPU_RESERVE_BYTES >> 20,
            available >> 20
        );
        return Ok(ExitCode::from(2));
    }
    let requirement = if allow_software {
        Requirement::AnyAdapter
    } else {
        Requirement::Hardware
    };
    let (_instance, adapters) = vulkan_adapters()?;
    let gpu = match open(&adapters, requirement) {
        Ok(gpu) => gpu,
        Err(error) => {
            eprintln!("NOT RUN: {error}");
            return Ok(ExitCode::from(2));
        }
    };

    let processors = thread::available_parallelism()?;
    let settings = settings(processors)?;
    let sorters = [
        Sorter::Reference,
        Sorter::Sequential,
        Sorter::Parallel(processors),
    ];
    // `create_new` never replaces earlier results.
    let mut file = File::create_new(&path)?;
    writeln!(file, "{}", environment(&settings, processors))?;
    let adapter = &gpu.summary;
    writeln!(
        file,
        "{{\"adapter\":{:?},\"kind\":\"{:?}\",\"driver\":{:?},\"driver_info\":{:?},\
         \"available_bytes_before\":{available}}}",
        adapter.name, adapter.kind, adapter.driver, adapter.driver_info
    )?;
    println!("| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std |");
    println!("|---|---:|---|---:|---:|---:|");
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
            let mut expected = input.keys().to_vec();
            reference_sort(&mut expected);
            let mut elapsed_ns = Vec::new();
            let mut stats = None;
            for round in 0..WARMUPS + REPETITIONS {
                let mut work = input.keys().to_vec();
                let begin = Instant::now();
                let sort_stats = device_sort(&gpu, &mut work, &settings.config)?;
                let elapsed = begin.elapsed().as_nanos() as u64;
                if work != expected {
                    return Err(format!("{name}, {count} keys: the GPU output differs").into());
                }
                if round >= WARMUPS {
                    elapsed_ns.push(elapsed);
                }
                stats = Some(sort_stats);
            }
            let load = ProcessorTime::others_since(start);
            writeln!(
                file,
                "{{\"input\":\"{name}\",\"count\":{count},\"other_programs_percent\":{load}}}"
            )?;
            eprintln!("{name}, {count} keys: other programs used {load}% of the machine");

            let reference = results
                .iter()
                .find(|result| result.sorter == Sorter::Reference)
                .and_then(|result| quartiles(&result.elapsed_ns))
                .map_or(f64::NAN, |quartiles| quartiles[1]);
            let mut rows: Vec<(String, &[u64])> = results
                .iter()
                .map(|result| (result.sorter.to_string(), &result.elapsed_ns[..]))
                .collect();
            rows.push(("gpu".to_string(), &elapsed_ns[..]));
            for result in &results {
                writeln!(
                    file,
                    "{{\"input\":\"{name}\",\"manifest\":{},\"sorter\":\"{}\",\"splits\":{},\"leaves\":{},\
                     \"valid\":true,\"elapsed_ns\":{:?}}}",
                    input.manifest_line(),
                    result.sorter,
                    result.splits,
                    result.leaves,
                    result.elapsed_ns,
                )?;
            }
            let stats = stats.ok_or("no GPU repetition")?;
            writeln!(
                file,
                "{{\"input\":\"{name}\",\"manifest\":{},\"sorter\":\"gpu\",\"nodes\":{},\"radix_nodes\":{},\
                 \"equal_nodes\":{},\"leaves\":{},\"max_depth\":{},\"valid\":true,\"elapsed_ns\":{elapsed_ns:?}}}",
                input.manifest_line(),
                stats.nodes,
                stats.radix_nodes,
                stats.equal_nodes,
                stats.leaves,
                stats.max_depth,
            )?;
            for (sorter, times) in rows {
                let [low, middle, high] = quartiles(times).ok_or("no repetition")?;
                println!(
                    "| {name} | {count} | {sorter} | {:.2} | {:.2} | {:.2} |",
                    middle / 1e6,
                    (high - low) / 1e6,
                    reference / middle,
                );
            }
        }
    }
    let after = available_bytes(&fs::read_to_string("/proc/meminfo")?).unwrap_or(0);
    writeln!(file, "{{\"available_bytes_after\":{after}}}")?;
    Ok(ExitCode::SUCCESS)
}
