//! Measures the cost of a transfer and of a submission on the GPU, and explains the time of `device_sort` with them
//! (P10.2, BENCHMARKS.md).
//!
//! Usage: `gpu_costs [--allow-software] OUTPUT [KEYS]`
//!
//! The file OUTPUT must not exist. It receives one JSON object per line: the environment and the adapter, every
//! measured time, the fitted models, the check of each model on sizes left out of its fit, and the breakdown of one
//! `device_sort` of KEYS uniform u64 keys (1,000,000 by default). A summary is printed as Markdown.
//!
//! The program exits with status 2, and measures nothing, when no hardware adapter has `SHADER_INT64` (unless
//! `--allow-software` is given) or when the system would keep less than `GPU_RESERVE_BYTES` of memory.

use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::process::ExitCode;
use std::thread;
use std::time::Instant;

use ralps_bench::{available_bytes, gpu_run_fits, quartiles, Distribution, InputSpec, Order};
use ralps_gpu::{
    device_sort, open, time_download, time_launch, time_pass_dispatch, time_upload,
    vulkan_adapters, GpuDevice, LaunchPipeline, LinearCost, Requirement,
};

mod common;

use common::{environment, settings, REPETITIONS, SEED, WARMUPS};

const USAGE: &str = "usage: gpu_costs [--allow-software] OUTPUT [KEYS]";

/// Transfer sizes, from one encoding to 64 MiB.
const SIZES: [u64; 9] = [
    8,
    1 << 10,
    1 << 14,
    1 << 16,
    1 << 18,
    1 << 20,
    1 << 22,
    1 << 24,
    1 << 26,
];

/// Repetitions of a launch, which is short.
const LAUNCHES: usize = 30;

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("gpu_costs: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Nanoseconds as a JSON number, or `null` when there is no estimate.
fn json_ns(ns: Option<f64>) -> String {
    ns.map_or("null".to_string(), |ns| format!("{ns:.0}"))
}

/// Nanoseconds as milliseconds for the Markdown table, or `n/a` when there is no estimate.
fn milliseconds(ns: Option<f64>) -> String {
    ns.map_or("n/a".to_string(), |ns| format!("{:.1}", ns / 1e6))
}

/// A shuffle of `0..count` from a linear congruential sequence.
fn order(count: usize, state: &mut u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    for index in (1..count).rev() {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        order.swap(index, (*state >> 33) as usize % (index + 1));
    }
    order
}

fn median(values: &[u64]) -> f64 {
    quartiles(values).map_or(f64::NAN, |quartiles| quartiles[1])
}

/// The fit of the sizes in `fit`, and its relative error at each size of `check`, as a JSON object.
fn model(
    name: &str,
    samples: &[(u64, u64)],
    fit: &[u64],
    check: &[u64],
) -> (String, Option<LinearCost>) {
    let chosen: Vec<(u64, u64)> = samples
        .iter()
        .copied()
        .filter(|(bytes, _)| fit.contains(bytes))
        .collect();
    match LinearCost::fit(&chosen) {
        Ok(cost) => {
            let errors: Vec<String> = check
                .iter()
                .map(|&bytes| {
                    let times: Vec<u64> = samples.iter().filter(|s| s.0 == bytes).map(|s| s.1).collect();
                    let measured = median(&times);
                    let error = (cost.estimate(bytes) - measured) / measured;
                    format!("{{\"bytes\":{bytes},\"measured_ns\":{measured:.0},\"relative_error\":{error:.3}}}")
                })
                .collect();
            let line = format!(
                "{{\"model\":\"{name}\",\"fit_bytes\":{fit:?},\"fixed_ns\":{:.0},\"ns_per_byte\":{:.4},\
                 \"bytes_per_second\":{:.0},\"checks\":[{}]}}",
                cost.fixed_ns,
                cost.ns_per_byte,
                cost.bytes_per_second(),
                errors.join(",")
            );
            (line, Some(cost))
        }
        Err(error) => (
            format!("{{\"model\":\"{name}\",\"fit_bytes\":{fit:?},\"error\":\"{error}\"}}"),
            None,
        ),
    }
}

/// `(bytes, elapsed ns)` of each measured transfer.
type Samples = Vec<(u64, u64)>;

fn measure_transfers(gpu: &GpuDevice) -> Result<(Samples, Samples), Box<dyn Error>> {
    let mut uploads = Vec::new();
    let mut downloads = Vec::new();
    let mut state = SEED;
    let jobs = SIZES.len() * 2;
    for round in 0..WARMUPS + REPETITIONS {
        for job in order(jobs, &mut state) {
            let bytes = SIZES[job / 2];
            let elapsed = if job % 2 == 0 {
                time_upload(gpu, bytes)?
            } else {
                time_download(gpu, bytes)?
            };
            if round >= WARMUPS {
                let list = if job % 2 == 0 {
                    &mut uploads
                } else {
                    &mut downloads
                };
                list.push((bytes, elapsed));
            }
        }
    }
    Ok((uploads, downloads))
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
    let keys: usize = arguments
        .next()
        .map_or(Ok(1_000_000), |keys| keys.parse())?;

    let available =
        available_bytes(&fs::read_to_string("/proc/meminfo")?).ok_or("no MemAvailable")?;
    let largest = (SIZES[SIZES.len() - 1] / 8) as usize;
    if !gpu_run_fits(available, keys.max(largest)) {
        eprintln!("NOT RUN: {} MiB of memory available", available >> 20);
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
    let mut file = File::create_new(&path)?;
    writeln!(file, "{}", environment(&settings, processors))?;
    let adapter = &gpu.summary;
    writeln!(
        file,
        "{{\"adapter\":{:?},\"kind\":\"{:?}\",\"driver\":{:?},\"driver_info\":{:?},\
         \"available_bytes_before\":{available}}}",
        adapter.name, adapter.kind, adapter.driver, adapter.driver_info
    )?;

    // Launches: an existing pipeline, then a pipeline made again as the passes do.
    let launch = LaunchPipeline::new(&gpu);
    let mut launches = Vec::new();
    let mut dispatches = Vec::new();
    for round in 0..WARMUPS + LAUNCHES {
        let (cached, rebuilt) = (time_launch(&gpu, &launch)?, time_pass_dispatch(&gpu)?);
        if round >= WARMUPS {
            launches.push(cached);
            dispatches.push(rebuilt);
        }
    }
    writeln!(
        file,
        "{{\"operation\":\"launch\",\"elapsed_ns\":{launches:?}}}"
    )?;
    writeln!(
        file,
        "{{\"operation\":\"pass_dispatch\",\"elapsed_ns\":{dispatches:?}}}"
    )?;

    let (uploads, downloads) = measure_transfers(&gpu)?;
    for (name, samples) in [("upload", &uploads), ("download", &downloads)] {
        for &bytes in &SIZES {
            let times: Vec<u64> = samples
                .iter()
                .filter(|s| s.0 == bytes)
                .map(|s| s.1)
                .collect();
            writeln!(
                file,
                "{{\"operation\":\"{name}\",\"bytes\":{bytes},\"elapsed_ns\":{times:?}}}"
            )?;
        }
    }
    // Each model is fitted on every other size of its range and checked on the others.
    let small_fit = [8, 1 << 14, 1 << 18];
    let small_check = [1 << 10, 1 << 16];
    let large_fit = [1 << 20, 1 << 24, 1 << 26];
    let large_check = [1 << 22];
    let mut costs = Vec::new();
    for (name, samples) in [("upload", &uploads), ("download", &downloads)] {
        let (small, _) = model(&format!("{name}_small"), samples, &small_fit, &small_check);
        let (large, cost) = model(&format!("{name}_large"), samples, &large_fit, &large_check);
        writeln!(file, "{small}")?;
        writeln!(file, "{large}")?;
        costs.push(cost);
    }

    // One sort, broken down with the measured costs.
    let input = InputSpec {
        distribution: Distribution::Uniform {
            low: 0,
            high: u64::MAX,
        },
        order: Order::Generated,
        count: keys,
        seed: SEED,
    }
    .build()?;
    let mut expected = input.keys().to_vec();
    expected.sort_unstable();
    let mut sorts = Vec::new();
    let mut counted = None;
    for round in 0..WARMUPS + REPETITIONS {
        let mut work = input.keys().to_vec();
        let before = gpu.counters();
        let start = Instant::now();
        device_sort(&gpu, &mut work, &settings.config)?;
        let elapsed = start.elapsed().as_nanos() as u64;
        if work != expected {
            return Err("the GPU output differs from the standard sort".into());
        }
        if round >= WARMUPS {
            sorts.push(elapsed);
            counted = Some((gpu.counters().since(before), elapsed));
        }
    }
    let (counted, last_ns) = counted.ok_or("no repetition")?;
    // The time of the last repetition as the counters split it: recording, waiting, and the host work between passes.
    let host_ns = last_ns.saturating_sub(counted.record_ns + counted.wait_ns);
    let launch_ns = median(&launches);
    let rebuild_ns = (median(&dispatches) - launch_ns).max(0.0);
    // A transfer without a model (its fit was refused) has no estimate, and then neither has the total.
    let transfer =
        |cost: &Option<LinearCost>, bytes: u64| cost.map(|cost| cost.ns_per_byte * bytes as f64);
    let parts = [
        ("submissions", Some(counted.submissions as f64 * launch_ns)),
        ("pipelines", Some(counted.pipelines as f64 * rebuild_ns)),
        (
            "uploaded_bytes",
            transfer(&costs[0], counted.uploaded_bytes),
        ),
        (
            "downloaded_bytes",
            transfer(&costs[1], counted.downloaded_bytes),
        ),
    ];
    let estimate: Option<f64> = parts.iter().map(|part| part.1).sum();
    let measured = median(&sorts);
    writeln!(
        file,
        "{{\"input\":\"uniform\",\"manifest\":{},\"sorter\":\"gpu\",\"elapsed_ns\":{sorts:?},\"counters\":{{\
         \"submissions\":{},\"pipelines\":{},\"uploaded_bytes\":{},\"downloaded_bytes\":{}}},\"estimate_ns\":{{{}}},\
         \"estimate_total_ns\":{},\"last_elapsed_ns\":{last_ns},\"record_ns\":{},\"wait_ns\":{},\
         \"host_ns\":{host_ns}}}",
        input.manifest_line(),
        counted.submissions,
        counted.pipelines,
        counted.uploaded_bytes,
        counted.downloaded_bytes,
        parts.iter().map(|(name, ns)| format!("\"{name}\":{}", json_ns(*ns))).collect::<Vec<_>>().join(","),
        json_ns(estimate),
        counted.record_ns,
        counted.wait_ns,
    )?;
    let after = available_bytes(&fs::read_to_string("/proc/meminfo")?).unwrap_or(0);
    writeln!(file, "{{\"available_bytes_after\":{after}}}")?;

    println!("| Operation | Median |");
    println!("|---|---:|");
    println!(
        "| launch of an existing pipeline | {:.1} µs |",
        launch_ns / 1e3
    );
    println!(
        "| dispatch that makes its pipeline | {:.1} µs |",
        median(&dispatches) / 1e3
    );
    for (name, samples) in [("upload", &uploads), ("download", &downloads)] {
        for &bytes in &SIZES {
            let times: Vec<u64> = samples
                .iter()
                .filter(|s| s.0 == bytes)
                .map(|s| s.1)
                .collect();
            println!(
                "| {name} of {bytes} bytes | {:.1} µs |",
                median(&times) / 1e3
            );
        }
    }
    println!();
    println!("| device_sort of {keys} keys | Count | Estimated ms |");
    println!("|---|---:|---:|");
    let counts = [
        counted.submissions,
        counted.pipelines,
        counted.uploaded_bytes,
        counted.downloaded_bytes,
    ];
    for ((name, ns), count) in parts.iter().zip(counts) {
        println!("| {name} | {count} | {} |", milliseconds(*ns));
    }
    println!("| estimate | | {} |", milliseconds(estimate));
    println!("| measured median | | {:.1} |", measured / 1e6);
    println!();
    println!("| Last repetition | ms |");
    println!("|---|---:|");
    println!(
        "| recording and submitting the passes | {:.1} |",
        counted.record_ns as f64 / 1e6
    );
    println!(
        "| waiting for the device and the mapping | {:.1} |",
        counted.wait_ns as f64 / 1e6
    );
    println!("| host work between passes | {:.1} |", host_ns as f64 / 1e6);
    println!("| total | {:.1} |", last_ns as f64 / 1e6);
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::{json_ns, milliseconds};

    #[test]
    fn a_missing_estimate_is_null_in_json_and_n_a_in_the_table() {
        assert_eq!(json_ns(None), "null");
        assert_eq!(json_ns(Some(1_234_567.4)), "1234567");
        assert_eq!(milliseconds(None), "n/a");
        assert_eq!(milliseconds(Some(1_250_000.0)), "1.2");
        assert_eq!(milliseconds(Some(1_350_000.0)), "1.4");
    }
}
