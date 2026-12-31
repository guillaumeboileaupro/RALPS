//! Measures where the GPU sort becomes cheaper than the CPU sorts, and checks the router of P10.4 against the measured
//! winner (P10.5, BENCHMARKS.md).
//!
//! Usage: `gpu_crossover [--allow-software] [--remedies] [--global-leaf-keys N] OUTPUT [KEYS...]`
//!
//! `--remedies` turns on the remedies of P13.1 and P13.2 in the parallel recursion and global leaves of
//! `REMEDY_GLOBAL_LEAF_KEYS` keys on the GPU, unless `--global-leaf-keys` gives another size (P13.5).
//!
//! With `--global-leaf-keys N`, `device_sort_with` sorts a node above the leaf capacity and of at most N keys in
//! global memory instead of splitting it (P13.4). N is recorded in the line of the adapter.
//!
//! For each size (256 to 2,097,152 uniform u64 keys by default), the standard sort and the parallel CPU recursion
//! are measured by `measure`, in a random order in each round, then `device_sort`. A `LinearCost` line is fitted to
//! the median time of each size for each sorter, and `crossover` gives where the GPU line is strictly below each CPU
//! line. At each size, `choose_route` with the fitted lines is compared with the sorter whose median was lower.
//!
//! The file OUTPUT must not exist. It receives one JSON object per line: the environment and the adapter, every
//! measured time, the fitted lines, the crossovers and the comparison at each size. A summary is printed as Markdown.
//! The program exits with status 2, and measures nothing, when no hardware adapter has `SHADER_INT64` (unless
//! `--allow-software` is given) or when the system would keep less than `GPU_RESERVE_BYTES` of memory.

use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::mem::size_of;
use std::process::ExitCode;
use std::thread;
use std::time::Instant;

use ralps_bench::{
    available_bytes, gpu_run_fits, measure, quartiles, Distribution, InputSpec, Order, Sorter,
    GPU_BYTES_PER_KEY, GPU_RESERVE_BYTES,
};
use ralps_core::reference_sort;
use ralps_gpu::{
    choose_route, crossover, device_sort_with, open, vulkan_adapters, Crossover, DeviceSortOptions,
    LinearCost, Requirement, Route, RoutePolicy,
};

#[path = "common/mod.rs"]
mod common;
use common::{
    environment, settings, with_remedies, ProcessorTime, REMEDY_GLOBAL_LEAF_KEYS, REPETITIONS,
    SEED, WARMUPS,
};

const USAGE: &str =
    "usage: gpu_crossover [--allow-software] [--remedies] [--global-leaf-keys N] OUTPUT [KEYS...]";
const SIZES: [usize; 8] = [
    256, 1_024, 4_096, 16_384, 65_536, 262_144, 1_048_576, 2_097_152,
];

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("gpu_crossover: {error}");
            ExitCode::FAILURE
        }
    }
}

fn median(values: &[u64]) -> f64 {
    quartiles(values).map_or(f64::NAN, |quartiles| quartiles[1])
}

/// Whether `bytes` lie within the measured sizes; outside them, a crossing is an extrapolation of the lines.
fn inside(bytes: f64, measured: (u64, u64)) -> bool {
    bytes >= measured.0 as f64 && bytes <= measured.1 as f64
}

/// The crossover as JSON.
fn crossover_json(crossing: Crossover, measured: (u64, u64)) -> String {
    match crossing {
        Crossover::Never => "{\"gpu_cheaper\":\"never\"}".to_string(),
        Crossover::Always => "{\"gpu_cheaper\":\"always\"}".to_string(),
        Crossover::Above { bytes } | Crossover::Below { bytes } => format!(
            "{{\"gpu_cheaper\":\"{}\",\"bytes\":{bytes:.0},\"inside_measured_sizes\":{}}}",
            if matches!(crossing, Crossover::Above { .. }) {
                "above"
            } else {
                "below"
            },
            inside(bytes, measured)
        ),
    }
}

/// The crossover for the Markdown summary, in u64 keys.
fn crossover_text(crossing: Crossover, measured: (u64, u64)) -> String {
    let describe = |side: &str, bytes: f64| {
        let note = if inside(bytes, measured) {
            ""
        } else {
            ", outside the measured sizes: an extrapolation of the lines"
        };
        format!("{side} {:.0} keys{note}", bytes / size_of::<u64>() as f64)
    };
    match crossing {
        Crossover::Never => "never".to_string(),
        Crossover::Always => "always".to_string(),
        Crossover::Above { bytes } => describe("above", bytes),
        Crossover::Below { bytes } => describe("below", bytes),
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
    let mut arguments = arguments.into_iter().peekable();
    let remedies = arguments
        .next_if(|argument| argument == "--remedies")
        .is_some();
    let global_leaf_keys = match arguments.next_if(|argument| argument == "--global-leaf-keys") {
        Some(_) => arguments.next().ok_or(USAGE)?.parse::<usize>()?,
        None if remedies => REMEDY_GLOBAL_LEAF_KEYS,
        None => 0,
    };
    let options = DeviceSortOptions { global_leaf_keys };
    let path = arguments.next().ok_or(USAGE)?;
    let mut sizes = arguments
        .map(|size| size.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    if sizes.is_empty() {
        sizes = SIZES.to_vec();
    }
    if sizes.len() < 2 {
        return Err("a line needs at least two sizes".into());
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
    let mut settings = settings(processors)?;
    if remedies {
        settings = with_remedies(settings);
    }
    let cpu_sorters = [Sorter::Reference, Sorter::Parallel(processors)];
    // `create_new` never replaces earlier results.
    let mut file = File::create_new(&path)?;
    writeln!(file, "{}", environment(&settings, processors))?;
    let adapter = &gpu.summary;
    writeln!(
        file,
        "{{\"adapter\":{:?},\"kind\":\"{:?}\",\"driver\":{:?},\"driver_info\":{:?},\
         \"available_bytes_before\":{available},\"global_leaf_keys\":{global_leaf_keys}}}",
        adapter.name, adapter.kind, adapter.driver, adapter.driver_info
    )?;

    // (bytes, ns) of every repetition, for the standard sort, the parallel recursion and the GPU.
    let mut samples: [Vec<(u64, u64)>; 3] = Default::default();
    let mut medians = Vec::new();
    for &count in &sizes {
        let input = InputSpec {
            distribution: Distribution::Uniform {
                low: 0,
                high: u64::MAX,
            },
            order: Order::Generated,
            count,
            seed: SEED,
        }
        .build()?;
        let bytes = (count * size_of::<u64>()) as u64;
        let start = ProcessorTime::now();
        let results = measure(
            input.keys(),
            &settings,
            &cpu_sorters,
            WARMUPS,
            REPETITIONS,
            SEED,
        )?;
        let mut expected = input.keys().to_vec();
        reference_sort(&mut expected);
        let mut gpu_ns = Vec::new();
        let mut shape = None;
        for round in 0..WARMUPS + REPETITIONS {
            let mut work = input.keys().to_vec();
            let before = gpu.counters();
            let begin = Instant::now();
            let stats = device_sort_with(&gpu, &mut work, &settings.config, &options)?;
            let elapsed = begin.elapsed().as_nanos() as u64;
            // The recursion is the same in every round, so the last one describes them all.
            shape = Some((stats, gpu.counters().since(before)));
            if work != expected {
                return Err(format!("{count} keys: the GPU output differs").into());
            }
            if round >= WARMUPS {
                gpu_ns.push(elapsed);
            }
        }
        let (stats, counted) = shape.ok_or("no GPU repetition")?;
        let load = ProcessorTime::others_since(start);
        eprintln!("{count} keys: other programs used {load}% of the machine");
        writeln!(
            file,
            "{{\"count\":{count},\"sorter\":\"gpu\",\"nodes\":{},\"leaves\":{},\"global_leaves\":{},\"max_depth\":{},\
             \"submissions\":{},\"pipelines\":{},\"record_ns\":{},\"wait_ns\":{}}}",
            stats.nodes,
            stats.leaves,
            stats.global_leaves,
            stats.max_depth,
            counted.submissions,
            counted.pipelines,
            counted.record_ns,
            counted.wait_ns,
        )?;
        let mut row = Vec::new();
        for (index, (sorter, times)) in results
            .iter()
            .map(|result| (result.sorter.to_string(), &result.elapsed_ns))
            .chain([("gpu".to_string(), &gpu_ns)])
            .enumerate()
        {
            writeln!(
                file,
                "{{\"manifest\":{},\"sorter\":\"{sorter}\",\"bytes\":{bytes},\"valid\":true,\
                 \"other_programs_percent\":{load},\"elapsed_ns\":{times:?}}}",
                input.manifest_line(),
            )?;
            samples[index].extend(times.iter().map(|&ns| (bytes, ns)));
            row.push(median(times));
        }
        medians.push((count, row, stats.nodes, counted.submissions));
    }

    let names = ["std", "parallel", "gpu"];
    let mut lines = Vec::new();
    for (name, sorter_samples) in names.iter().zip(&samples) {
        let line = LinearCost::fit(sorter_samples)?;
        writeln!(
            file,
            "{{\"model\":\"{name}\",\"fixed_ns\":{:.0},\"ns_per_byte\":{:.4}}}",
            line.fixed_ns, line.ns_per_byte
        )?;
        lines.push(line);
    }
    let gpu_line = lines[2];
    let bytes_of = |count: usize| (count * size_of::<u64>()) as u64;
    let measured = (
        bytes_of(*sizes.iter().min().ok_or(USAGE)?),
        bytes_of(*sizes.iter().max().ok_or(USAGE)?),
    );
    let crossings = [
        crossover(&gpu_line, &lines[0]),
        crossover(&gpu_line, &lines[1]),
    ];
    for (name, crossing) in names.iter().zip(crossings) {
        writeln!(
            file,
            "{{\"crossover\":\"gpu_vs_{name}\",\"result\":{}}}",
            crossover_json(crossing, measured)
        )?;
    }

    // At each size, the router with the fitted lines against the measured winner.
    let budget = available.saturating_sub(GPU_RESERVE_BYTES);
    let mut agreements = 0;
    let mut table = Vec::new();
    for (count, row, nodes, submissions) in &medians {
        for (index, name) in names[..2].iter().enumerate() {
            let policy = RoutePolicy {
                gpu: gpu_line,
                cpu: lines[index],
                available_device_bytes: budget,
            };
            let route = choose_route(
                *count,
                size_of::<u64>(),
                &settings.config,
                Some(&gpu.summary),
                &policy,
            );
            let routed_gpu = matches!(route, Route::Gpu { .. });
            let measured_gpu = row[2] < row[index];
            agreements += usize::from(routed_gpu == measured_gpu);
            writeln!(
                file,
                "{{\"count\":{count},\"against\":\"{name}\",\"routed\":\"{}\",\"measured_winner\":\"{}\",\
                 \"cpu_median_ns\":{:.0},\"gpu_median_ns\":{:.0}}}",
                if routed_gpu { "gpu" } else { "cpu" },
                if measured_gpu { "gpu" } else { "cpu" },
                row[index],
                row[2],
            )?;
            table.push((
                *count,
                *name,
                row[index],
                row[2],
                routed_gpu,
                measured_gpu,
                *nodes,
                *submissions,
            ));
        }
    }
    let after = available_bytes(&fs::read_to_string("/proc/meminfo")?).unwrap_or(0);
    writeln!(
        file,
        "{{\"agreements\":{agreements},\"comparisons\":{},\"available_bytes_after\":{after}}}",
        table.len()
    )?;

    println!("| Keys | CPU sorter | CPU ms | GPU ms | GPU split nodes | GPU submissions | Routed | Faster |");
    println!("|---:|---|---:|---:|---:|---:|---|---|");
    let side = |gpu: bool| if gpu { "gpu" } else { "cpu" };
    for &(count, name, cpu, gpu, routed, measured, nodes, submissions) in &table {
        println!(
            "| {count} | {name} | {:.3} | {:.3} | {nodes} | {submissions} | {} | {} |",
            cpu / 1e6,
            gpu / 1e6,
            side(routed),
            side(measured)
        );
    }
    println!();
    println!("| Line | Fixed ms | ns per byte |");
    println!("|---|---:|---:|");
    for (name, line) in names.iter().zip(&lines) {
        println!(
            "| {name} | {:.3} | {:.3} |",
            line.fixed_ns / 1e6,
            line.ns_per_byte
        );
    }
    println!();
    let gpu_wins = table.iter().filter(|row| row.5).count();
    println!(
        "The GPU median is lower in {gpu_wins} of {} comparisons.",
        table.len()
    );
    println!(
        "Router and measured winner agree in {agreements} of {} comparisons.",
        table.len()
    );
    println!(
        "GPU cheaper than std: {}.",
        crossover_text(crossings[0], measured)
    );
    println!(
        "GPU cheaper than parallel: {}.",
        crossover_text(crossings[1], measured)
    );
    Ok(ExitCode::SUCCESS)
}
