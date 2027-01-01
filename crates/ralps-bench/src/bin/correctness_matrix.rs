//! Runs the correctness matrix of P11.1 (BENCHMARKS.md): every sorter on every key type, distribution, order and
//! size, each output checked by `check_sorted` and against the bits of `reference_sort`.
//!
//! Usage: `correctness_matrix [--sampled-splitters] [--samplesort] OUTPUT [KEYS...]`
//!
//! With `--sampled-splitters`, every recursion also counts the grid of sampled splitters at every node and lets the
//! score choose it (P13.3). The setting is recorded in the environment line.
//!
//! With `--samplesort`, each configuration also runs `samplesort` of `ralps-cpu` on each pool, as `samplesort-N`
//! (P14.2). It reads the settings of the configuration.
//!
//! The sizes default to 0, 1, 2, 3, 1,000, 10,000, 100,000 and 1,000,000 keys. The sorters are the sequential
//! recursion and the parallel recursion with 1, 2, 4, 8 and all the logical processors, with the default grid and
//! with a grid of 16 intervals whose fallback grids are used more often. With the `gpu` feature and a hardware
//! adapter, `device_sort` and `hybrid_sort` (routed to the GPU, with the parallel recursion as fallback) run with the
//! default grid; without an adapter they are recorded as not run.
//!
//! The file OUTPUT must not exist. It receives one JSON object per line: the environment, then for each input its
//! manifest line and the hash of the reference output, and one line per sorter with its result. A summary is printed
//! as Markdown. The program exits with status 1 when a cell fails.

use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::num::NonZeroUsize;
use std::process::ExitCode;
use std::thread;

use ralps_bench::{
    hash_keys, matrix_distributions, run_cell, CellFailure, GeneratedKey, InputSpec, MATRIX_ORDERS,
};
use ralps_core::{reference_sort, BlockSettings, Fallback, SortParameters};
use ralps_cpu::CpuPool;

#[path = "common/mod.rs"]
mod common;
use common::{environment, settings, SEED};

const USAGE: &str =
    "usage: correctness_matrix [--sampled-splitters] [--samplesort] OUTPUT [KEYS...]";
const SIZES: [usize; 8] = [0, 1, 2, 3, 1_000, 10_000, 100_000, 1_000_000];

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("correctness_matrix: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The settings of a grid of 16 intervals: more nodes, and fallback grids on more of them.
fn small_grid(default: &BlockSettings) -> Result<BlockSettings, Box<dyn Error>> {
    Ok(BlockSettings {
        config: SortParameters {
            grid_intervals: 16,
            small_node_keys: 256,
            chunk_keys: 4_096,
            max_depth: 16,
        }
        .validate()?,
        fallback: Some(Fallback {
            sample_keys: 512,
            quantile_bins: 64,
            digit_bits: 6,
        }),
        ..*default
    })
}

/// The GPU of the matrix, when the `gpu` feature is on and a hardware adapter has `SHADER_INT64`.
#[cfg(feature = "gpu")]
mod gpu {
    use ralps_core::{BlockSettings, SortKey};
    use ralps_cpu::CpuPool;
    use ralps_gpu::{device_sort, hybrid_sort, GpuDevice, LinearCost, Route, RoutePolicy};
    pub type Gpu = GpuDevice;

    pub fn device<K: SortKey>(
        gpu: &Gpu,
        keys: &mut [K],
        settings: &BlockSettings,
    ) -> Result<(), String> {
        device_sort(gpu, keys, &settings.config)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    /// `hybrid_sort` with costs that send every block to the GPU, and the parallel recursion as fallback. A block
    /// that fell back to the CPU is an error of the cell, because the GPU was meant to sort it.
    pub fn hybrid<K: SortKey>(
        gpu: &Gpu,
        pool: &CpuPool,
        keys: &mut [K],
        settings: &BlockSettings,
    ) -> Result<(), String> {
        let policy = RoutePolicy {
            gpu: LinearCost {
                fixed_ns: 0.0,
                ns_per_byte: 0.0,
            },
            cpu: LinearCost {
                fixed_ns: 1.0,
                ns_per_byte: 1.0,
            },
            available_device_bytes: u64::MAX,
        };
        let mut fallback = Ok(());
        let routed = hybrid_sort(Some(gpu), keys, &settings.config, &policy, |keys| {
            fallback = ralps_cpu::sort_block(pool, keys, settings, |_| {})
                .map(|_| ())
                .map_err(|error| format!("{error:?}"));
        });
        fallback?;
        match routed.route {
            Route::Gpu { .. } => Ok(()),
            other => Err(format!("routed to the CPU: {other:?}")),
        }
    }
}

/// The sorters of one configuration.
struct Sorters<'a> {
    name: &'static str,
    settings: &'a BlockSettings,
    pools: &'a [(usize, CpuPool)],
    /// Also run `samplesort` on each pool.
    samplesort: bool,
    #[cfg(feature = "gpu")]
    gpu: Option<&'a gpu::Gpu>,
}

/// Counts of the matrix.
#[derive(Default)]
struct Totals {
    cells: usize,
    failures: Vec<String>,
    by_type: Vec<(&'static str, usize, usize)>,
}

fn check_type<K: GeneratedKey>(
    file: &mut File,
    sizes: &[usize],
    (low, high, large): (K, K, K),
    configurations: &[Sorters],
    totals: &mut Totals,
) -> Result<(), Box<dyn Error>> {
    let (start_cells, start_failures) = (totals.cells, totals.failures.len());
    for (distribution_name, distribution) in matrix_distributions(low, high, large) {
        for order in MATRIX_ORDERS {
            for &count in sizes {
                let input = InputSpec {
                    distribution: distribution.clone(),
                    order,
                    count,
                    seed: SEED,
                }
                .build()?;
                let keys = input.keys();
                let mut expected = keys.to_vec();
                reference_sort(&mut expected);
                writeln!(
                    file,
                    "{{\"manifest\":{},\"distribution\":\"{distribution_name}\",\"reference_sha256\":\"{}\"}}",
                    input.manifest_line(),
                    hash_keys(&expected)
                )?;
                for configuration in configurations {
                    let settings = configuration.settings;
                    let mut cells: Vec<(String, Result<(), CellFailure>)> = vec![(
                        "sequential".to_string(),
                        run_cell(keys, &expected, |work| {
                            ralps_core::sort_block(work, settings, |_| {})
                                .map(|_| ())
                                .map_err(|error| format!("{error:?}"))
                        }),
                    )];
                    for (workers, pool) in configuration.pools {
                        let result = run_cell(keys, &expected, |work| {
                            ralps_cpu::sort_block(pool, work, settings, |_| {})
                                .map(|_| ())
                                .map_err(|error| format!("{error:?}"))
                        });
                        cells.push((format!("parallel-{workers}"), result));
                    }
                    if configuration.samplesort {
                        for (workers, pool) in configuration.pools {
                            let result = run_cell(keys, &expected, |work| {
                                ralps_cpu::samplesort(pool, work, settings)
                                    .map(|_| ())
                                    .map_err(|error| format!("{error:?}"))
                            });
                            cells.push((format!("samplesort-{workers}"), result));
                        }
                    }
                    #[cfg(feature = "gpu")]
                    if let Some(gpu) = configuration.gpu {
                        let pool = &configuration.pools[configuration.pools.len() - 1].1;
                        cells.push((
                            "gpu".to_string(),
                            run_cell(keys, &expected, |work| gpu::device(gpu, work, settings)),
                        ));
                        cells.push((
                            "hybrid".to_string(),
                            run_cell(keys, &expected, |work| {
                                gpu::hybrid(gpu, pool, work, settings)
                            }),
                        ));
                    }
                    for (sorter, result) in cells {
                        totals.cells += 1;
                        let (valid, failure) = match &result {
                            Ok(()) => (true, String::new()),
                            Err(failure) => (false, failure.to_string()),
                        };
                        writeln!(
                            file,
                            "{{\"key\":\"{}\",\"distribution\":\"{distribution_name}\",\"order\":\"{order:?}\",\
                             \"count\":{count},\"configuration\":\"{}\",\"sorter\":\"{sorter}\",\
                             \"valid\":{valid},\"failure\":{failure:?}}}",
                            K::NAME,
                            configuration.name,
                        )?;
                        if !valid {
                            totals.failures.push(format!(
                                "{} {distribution_name} {order:?} {count} {} {sorter}: {failure}",
                                K::NAME,
                                configuration.name
                            ));
                        }
                    }
                }
            }
        }
    }
    totals.by_type.push((
        K::NAME,
        totals.cells - start_cells,
        totals.failures.len() - start_failures,
    ));
    eprintln!("{}: {} cells", K::NAME, totals.cells - start_cells);
    Ok(())
}

fn run() -> Result<ExitCode, Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1).peekable();
    let sampled_splitters = arguments
        .next_if(|argument| argument == "--sampled-splitters")
        .is_some();
    let samplesort = arguments
        .next_if(|argument| argument == "--samplesort")
        .is_some();
    let path = arguments.next().ok_or(USAGE)?;
    let mut sizes = arguments
        .map(|size| size.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    if sizes.is_empty() {
        sizes = SIZES.to_vec();
    }
    let processors = thread::available_parallelism()?;
    let mut default = settings(processors)?;
    default.sampled_splitters = sampled_splitters;
    let small = small_grid(&default)?;
    let mut workers: Vec<usize> = [1, 2, 4, 8, processors.get()]
        .into_iter()
        .filter(|&workers| workers <= processors.get())
        .collect();
    workers.dedup();
    let pools = workers
        .iter()
        .map(|&workers| {
            let pool = CpuPool::new(NonZeroUsize::new(workers).unwrap_or(NonZeroUsize::MIN))?;
            Ok((workers, pool))
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    // `create_new` never replaces earlier results.
    let mut file = File::create_new(&path)?;
    writeln!(file, "{}", environment(&default, processors))?;
    // The instance must outlive the device.
    #[cfg(feature = "gpu")]
    let listed = ralps_gpu::vulkan_adapters();
    #[cfg(feature = "gpu")]
    let opened = match &listed {
        Ok((_, adapters)) => ralps_gpu::open(adapters, ralps_gpu::Requirement::Hardware)
            .map_err(|error| error.to_string()),
        Err(error) => Err(error.to_string()),
    };
    #[cfg(feature = "gpu")]
    match &opened {
        Ok(gpu) => writeln!(
            file,
            "{{\"adapter\":{:?},\"kind\":\"{:?}\",\"driver_info\":{:?}}}",
            gpu.summary.name, gpu.summary.kind, gpu.summary.driver_info
        )?,
        Err(reason) => {
            writeln!(file, "{{\"gpu\":\"NOT RUN\",\"reason\":{reason:?}}}")?;
            eprintln!("GPU NOT RUN: {reason}");
        }
    }
    #[cfg(not(feature = "gpu"))]
    writeln!(
        file,
        "{{\"gpu\":\"NOT RUN\",\"reason\":\"built without the gpu feature\"}}"
    )?;

    let configurations = [
        Sorters {
            name: "default",
            settings: &default,
            pools: &pools,
            samplesort,
            #[cfg(feature = "gpu")]
            gpu: opened.as_ref().ok(),
        },
        Sorters {
            name: "grid-16",
            settings: &small,
            pools: &pools,
            samplesort,
            #[cfg(feature = "gpu")]
            gpu: None,
        },
    ];
    let mut totals = Totals::default();
    check_type(
        &mut file,
        &sizes,
        (0_u32, u32::MAX, 1_000_000),
        &configurations,
        &mut totals,
    )?;
    check_type(
        &mut file,
        &sizes,
        (0_u64, u64::MAX, 1_000_000),
        &configurations,
        &mut totals,
    )?;
    check_type(
        &mut file,
        &sizes,
        (i32::MIN, i32::MAX, 1_000_000),
        &configurations,
        &mut totals,
    )?;
    check_type(
        &mut file,
        &sizes,
        (i64::MIN, i64::MAX, 1_000_000),
        &configurations,
        &mut totals,
    )?;
    check_type(
        &mut file,
        &sizes,
        (f32::MIN, f32::MAX, 1e6),
        &configurations,
        &mut totals,
    )?;
    check_type(
        &mut file,
        &sizes,
        (f64::MIN, f64::MAX, 1e6),
        &configurations,
        &mut totals,
    )?;
    writeln!(
        file,
        "{{\"cells\":{},\"failures\":{}}}",
        totals.cells,
        totals.failures.len()
    )?;

    println!("| Key | Cells | Failures |");
    println!("|---|---:|---:|");
    for (key, cells, failures) in &totals.by_type {
        println!("| {key} | {cells} | {failures} |");
    }
    println!("| all | {} | {} |", totals.cells, totals.failures.len());
    for failure in &totals.failures {
        println!("- FAIL {failure}");
    }
    Ok(if totals.failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}
