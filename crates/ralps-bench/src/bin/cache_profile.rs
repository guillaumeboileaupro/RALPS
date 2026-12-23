//! Times the memory passes of a split for growing blocks and for growing numbers of threads, to see where the
//! caches and the memory bandwidth limit them (P08.5, BENCHMARKS.md).
//!
//! Usage: `cache_profile OUTPUT`
//!
//! The file OUTPUT must not exist. It receives one JSON object per line: the environment and the caches first,
//! then one object per block size and number of threads. The medians are printed in nanoseconds per key.

use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::num::NonZeroUsize;
use std::time::Instant;

use ralps_bench::{quartiles, time_memory_passes, Distribution, InputSpec, MemoryPasses, Order};
use ralps_core::reference_sort;
use ralps_cpu::CpuPool;

mod common;

use common::{environment, settings, ProcessorTime, REPETITIONS, SEED, WARMUPS};

/// Block sizes, from 8 KiB to 128 MiB of u64 keys: within the first cache level up to far beyond the last one.
const SIZES: [usize; 8] = [
    1 << 10,
    1 << 12,
    1 << 14,
    1 << 16,
    1 << 18,
    1 << 20,
    1 << 22,
    1 << 24,
];
/// Each measured repetition processes at least this many keys, so that its median depends less on noise. Each call is
/// still timed on its own, so the time of starting and stopping a timer is in every call: about 20 ns on the laptop of
/// the report, which makes the read and the copy of the smallest block 16 % to 24 % too long.
const KEYS_PER_REPETITION: usize = 1 << 22;
/// Numbers of threads for the largest block.
const THREADS: [usize; 5] = [1, 2, 4, 6, 12];

/// The caches of the first processor and the memory nodes, as a JSON object, from the Linux files.
fn memory_layout() -> String {
    let read = |path: String| fs::read_to_string(path).map(|text| text.trim().to_string());
    let mut caches = Vec::new();
    for index in 0.. {
        let base = format!("/sys/devices/system/cpu/cpu0/cache/index{index}");
        let (Ok(level), Ok(kind), Ok(size), Ok(shared)) = (
            read(format!("{base}/level")),
            read(format!("{base}/type")),
            read(format!("{base}/size")),
            read(format!("{base}/shared_cpu_list")),
        ) else {
            break;
        };
        caches.push(format!(
            "{{\"level\":{level:?},\"type\":{kind:?},\"size\":{size:?},\"shared_with\":{shared:?}}}"
        ));
    }
    let nodes = fs::read_dir("/sys/devices/system/node").map_or(0, |entries| {
        let is_node = |name: &str| {
            name.strip_prefix("node")
                .is_some_and(|rest| rest.parse::<u32>().is_ok())
        };
        entries
            .filter_map(Result::ok)
            .filter(|entry| is_node(&entry.file_name().to_string_lossy()))
            .count()
    });
    format!(
        "{{\"caches\":[{}],\"memory_nodes\":{nodes}}}",
        caches.join(",")
    )
}

/// One time of the passes.
type Part = fn(&MemoryPasses) -> u64;

/// Medians in nanoseconds per key of each part.
fn summary(rounds: &[(MemoryPasses, u64)], keys: usize) -> String {
    let parts: [(&str, Part); 4] = [
        ("read", |passes| passes.read_ns),
        ("copy", |passes| passes.copy_ns),
        ("count", |passes| passes.count_ns),
        ("scatter", |passes| passes.scatter_ns),
    ];
    let median = |values: Vec<u64>| {
        quartiles(&values).map_or(f64::NAN, |quartiles| quartiles[1]) / keys as f64
    };
    let mut fields: Vec<String> = parts
        .iter()
        .map(|(name, part)| {
            format!(
                "{name} {:.2}",
                median(rounds.iter().map(|(passes, _)| part(passes)).collect())
            )
        })
        .collect();
    fields.push(format!(
        "std {:.2}",
        median(rounds.iter().map(|&(_, sort)| sort).collect())
    ));
    fields.join(", ")
}

/// Time `calls` calls of every pass and of the reference sort, per round.
fn measure(
    pool: &CpuPool,
    keys: &[u64],
    calls: usize,
    sort: bool,
) -> Result<Vec<(MemoryPasses, u64)>, Box<dyn Error>> {
    let processors = std::thread::available_parallelism()?;
    let settings = settings(processors)?;
    let mut rounds = Vec::new();
    for round in 0..WARMUPS + REPETITIONS {
        let mut total = MemoryPasses::default();
        let mut sort_ns = 0;
        for _ in 0..calls {
            let passes = time_memory_passes(pool, keys, &settings)?;
            total.read_ns += passes.read_ns;
            total.copy_ns += passes.copy_ns;
            total.count_ns += passes.count_ns;
            total.scatter_ns += passes.scatter_ns;
            if sort {
                let mut work = keys.to_vec();
                let start = Instant::now();
                reference_sort(&mut work);
                sort_ns += start.elapsed().as_nanos() as u64;
            }
        }
        if round >= WARMUPS {
            rounds.push((total, sort_ns));
        }
    }
    Ok(rounds)
}

fn write_rounds(
    file: &mut File,
    manifest: &str,
    threads: usize,
    calls: usize,
    load: &str,
    rounds: &[(MemoryPasses, u64)],
) -> std::io::Result<()> {
    let series = |part: Part| {
        rounds
            .iter()
            .map(|(passes, _)| part(passes))
            .collect::<Vec<_>>()
    };
    writeln!(
        file,
        "{{\"manifest\":{manifest},\"threads\":{threads},\"calls_per_repetition\":{calls},\
         \"other_programs_percent\":{load},\"read_ns\":{:?},\"copy_ns\":{:?},\"count_ns\":{:?},\
         \"scatter_ns\":{:?},\"std_ns\":{:?}}}",
        series(|passes| passes.read_ns),
        series(|passes| passes.copy_ns),
        series(|passes| passes.count_ns),
        series(|passes| passes.scatter_ns),
        rounds.iter().map(|&(_, sort)| sort).collect::<Vec<_>>(),
    )
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: cache_profile OUTPUT")?;
    let processors = std::thread::available_parallelism()?;
    // `create_new` never replaces earlier results.
    let mut file = File::create_new(&path)?;
    writeln!(file, "{}", environment(&settings(processors)?, processors))?;
    writeln!(file, "{}", memory_layout())?;
    let one = CpuPool::new(NonZeroUsize::MIN)?;
    let largest = SIZES[SIZES.len() - 1];
    for &count in &SIZES {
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
        let calls = (KEYS_PER_REPETITION / count).max(1);
        let threads: &[usize] = if count == largest { &THREADS } else { &[1] };
        for &workers in threads {
            let pool = if workers == 1 {
                None
            } else {
                Some(CpuPool::new(
                    NonZeroUsize::new(workers).ok_or("no thread")?,
                )?)
            };
            let pool = pool.as_ref().unwrap_or(&one);
            let start = ProcessorTime::now();
            let rounds = measure(pool, input.keys(), calls, workers == 1)?;
            let load = ProcessorTime::others_since(start);
            write_rounds(
                &mut file,
                &input.manifest_line(),
                workers,
                calls,
                &load,
                &rounds,
            )?;
            println!(
                "{count} keys, {workers} threads, other programs {load}%: {}",
                summary(&rounds, count * calls)
            );
        }
    }
    Ok(())
}
