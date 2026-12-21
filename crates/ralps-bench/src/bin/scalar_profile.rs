//! Times the parts of the recursion on one thread, to find what must be optimized (BENCHMARKS.md).
//!
//! Usage: `scalar_profile OUTPUT [KEYS]...`
//!
//! The file OUTPUT must not exist. It receives one JSON object per line: the environment first, then for each
//! input the times of the reference sort, of the recursion with three variants of the settings, and of the
//! parts of its first split. The medians are printed.

use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::num::NonZeroUsize;
use std::time::Instant;

use ralps_bench::{quartiles, time_kernels, time_recursion, InputSpec, Kernels, RecursionProfile};
use ralps_core::{reference_sort, BlockSettings, CostModel, SortParameters};

mod common;

use common::{environment, inputs, settings, ProcessorTime, REPETITIONS, SEED, WARMUPS};

/// The settings of `worker_scaling`, and two variants that split less.
fn variants(base: BlockSettings) -> Result<[(&'static str, BlockSettings); 3], Box<dyn Error>> {
    let one_level = SortParameters {
        max_depth: 1,
        ..SortParameters::default()
    };
    let model = CostModel {
        workers: NonZeroUsize::MIN,
        ..base.model
    };
    Ok([
        ("base", base),
        (
            "one_level",
            BlockSettings {
                config: one_level.validate()?,
                ..base
            },
        ),
        // The score then compares the work of one thread.
        ("one_worker_score", BlockSettings { model, ..base }),
    ])
}

fn recursion_fields(profile: &RecursionProfile) -> [(&'static str, u64); 9] {
    [
        ("total_ns", profile.total_ns),
        ("bounds_ns", profile.bounds_ns),
        ("count_ns", profile.count_ns),
        ("scatter_ns", profile.scatter_ns),
        ("planning_ns", profile.planning_ns),
        ("leaves_ns", profile.leaves_ns),
        ("splits", profile.splits),
        ("count_passes", profile.count_passes),
        ("leaves", profile.leaves),
    ]
}

fn kernel_fields(kernels: &Kernels) -> [(&'static str, u64); 7] {
    [
        ("cells", kernels.cells as u64),
        ("read_ns", kernels.read_ns),
        ("search_ns", kernels.search_ns),
        ("count_ns", kernels.count_ns),
        ("bin_ns", kernels.bin_ns),
        ("place_ns", kernels.place_ns),
        ("scatter_ns", kernels.scatter_ns),
    ]
}

/// Values of one part of an input, by field and in the order of the repetitions.
struct Series {
    name: &'static str,
    fields: Vec<(&'static str, Vec<u64>)>,
}

impl Series {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            fields: Vec::new(),
        }
    }

    fn add(&mut self, values: &[(&'static str, u64)]) {
        if self.fields.is_empty() {
            self.fields = values
                .iter()
                .map(|&(field, _)| (field, Vec::new()))
                .collect();
        }
        for ((_, series), &(_, value)) in self.fields.iter_mut().zip(values) {
            series.push(value);
        }
    }

    fn json(&self) -> String {
        let fields: Vec<String> = self
            .fields
            .iter()
            .map(|(name, values)| format!("\"{name}\":{values:?}"))
            .collect();
        fields.join(",")
    }

    /// Medians, with the times in nanoseconds per key.
    fn summary(&self, keys: usize) -> String {
        let median = |(name, values): &(&str, Vec<u64>)| {
            let median = quartiles(values).map_or(f64::NAN, |quartiles| quartiles[1]);
            match name.strip_suffix("_ns") {
                Some(part) => format!("{part} {:.1}", median / keys as f64),
                None => format!("{name} {median}"),
            }
        };
        self.fields
            .iter()
            .map(median)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let path = arguments
        .next()
        .ok_or("usage: scalar_profile OUTPUT [KEYS]...")?;
    let mut sizes = arguments
        .map(|size| size.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    if sizes.is_empty() {
        sizes = vec![1_000_000, 10_000_000];
    }
    let processors = std::thread::available_parallelism()?;
    let base = settings(processors)?;
    let variants = variants(base)?;
    // `create_new` never replaces earlier results.
    let mut file = File::create_new(&path)?;
    writeln!(file, "{}", environment(&base, processors))?;
    for &count in &sizes {
        for (name, distribution, order) in inputs() {
            let input = InputSpec {
                distribution,
                order,
                count,
                seed: SEED,
            }
            .build()?;
            let keys = input.keys();
            let start = ProcessorTime::now();
            let mut series: Vec<Series> = ["std", "kernels"]
                .into_iter()
                .chain(variants.map(|(name, _)| name))
                .map(Series::new)
                .collect();
            for round in 0..WARMUPS + REPETITIONS {
                // Every round starts with another part, so no part always follows the same one.
                for step in 0..series.len() {
                    let part = (round + step) % series.len();
                    let values = match part {
                        0 => {
                            let mut work = keys.to_vec();
                            let start = Instant::now();
                            reference_sort(&mut work);
                            vec![("total_ns", start.elapsed().as_nanos() as u64)]
                        }
                        1 => kernel_fields(&time_kernels(keys, &base)?).to_vec(),
                        _ => {
                            let (_, settings) = &variants[part - 2];
                            recursion_fields(&time_recursion(keys, settings)?).to_vec()
                        }
                    };
                    if round >= WARMUPS {
                        series[part].add(&values);
                    }
                }
            }
            let load = ProcessorTime::others_since(start);
            println!("{name}, {count} keys, other programs {load}%, times in ns per key");
            for part in &series {
                writeln!(
                    file,
                    "{{\"input\":\"{name}\",\"manifest\":{},\"other_programs_percent\":{load},\
                     \"part\":\"{}\",{}}}",
                    input.manifest_line(),
                    part.name,
                    part.json(),
                )?;
                println!("  {}: {}", part.name, part.summary(count));
            }
        }
    }
    Ok(())
}
