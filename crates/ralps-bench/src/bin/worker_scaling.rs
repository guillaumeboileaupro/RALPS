//! Measures how the parallel recursion scales with the number of workers (BENCHMARKS.md).
//!
//! Usage: `worker_scaling OUTPUT [KEYS]...`
//!
//! The file OUTPUT must not exist. It receives one JSON object per line: the environment first, then one
//! line per input and sorter with every measured time, and lines with the passes of the first split and the
//! processor time that other programs used. A summary is printed as a Markdown table.

use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::num::NonZeroUsize;
use std::process::Command;
use std::thread;

use ralps_bench::{measure, quartiles, time_root_split, Distribution, InputSpec, Order, Sorter};
use ralps_core::{BlockSettings, CostModel, Fallback, MemoryBudget, SortParameters};

const WARMUPS: usize = 3;
const REPETITIONS: usize = 10;
const SEED: u64 = 42;
/// Paths of the code that is measured.
const SORT_CODE: [&str; 4] = [
    "Cargo.toml",
    "Cargo.lock",
    "crates/ralps-core",
    "crates/ralps-cpu",
];

fn inputs() -> [(&'static str, Distribution<u64>, Order); 6] {
    let uniform = || Distribution::Uniform {
        low: 0,
        high: u64::MAX,
    };
    let cluster = 1 << 40;
    [
        ("uniform", uniform(), Order::Generated),
        (
            "log-uniform",
            Distribution::LogUniform {
                low: 1,
                high: u64::MAX,
            },
            Order::Generated,
        ),
        (
            "zipf",
            Distribution::Zipf {
                ranks: 1_000_000,
                exponent: 1.0,
            },
            Order::Generated,
        ),
        // Three narrow ranges, far from each other.
        (
            "clusters",
            Distribution::Clusters {
                ranges: vec![
                    (0, 1_000),
                    (cluster, cluster + 1_000_000),
                    (u64::MAX - 1_000, u64::MAX),
                ],
            },
            Order::Generated,
        ),
        (
            "constant",
            Distribution::Constant { key: 7 },
            Order::Generated,
        ),
        ("sorted", uniform(), Order::Ascending),
    ]
}

/// The same settings for every number of workers, so that every sorter does the same recursion.
fn settings(processors: NonZeroUsize) -> Result<BlockSettings, Box<dyn Error>> {
    Ok(BlockSettings {
        config: SortParameters::default().validate()?,
        model: CostModel {
            workers: processors,
            ..CostModel::default()
        },
        overdecomposition: NonZeroUsize::new(4).unwrap_or(NonZeroUsize::MIN),
        tolerance_percent: 10,
        fallback: Some(Fallback {
            sample_keys: 4_096,
            quantile_bins: 256,
            digit_bits: 8,
        }),
        budget: MemoryBudget::Unlimited,
    })
}

/// Output of a command in one line, or "unknown".
fn command(program: &str, arguments: &[&str]) -> String {
    let output = Command::new(program).args(arguments).output();
    match output {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout)
            .trim()
            .replace('\n', "; "),
        _ => "unknown".to_string(),
    }
}

/// First line of a file that contains `key`, without the part before ':', or "unknown".
fn file_value(path: &str, key: &str) -> String {
    let text = fs::read_to_string(path).unwrap_or_default();
    let line = text.lines().find(|line| line.contains(key));
    let value = line.map(|line| line.rsplit(':').next().unwrap_or(line).trim());
    value.unwrap_or("unknown").to_string()
}

/// Processor time since the start of the system, in clock ticks.
#[derive(Clone, Copy)]
struct ProcessorTime {
    /// Every processor, idle or not.
    all: u64,
    idle: u64,
    /// This program, with all its threads.
    own: u64,
}

impl ProcessorTime {
    /// `None` when the system does not have the Linux files.
    fn now() -> Option<Self> {
        let number = |text: &str| text.parse::<u64>().ok();
        let stat = fs::read_to_string("/proc/stat").ok()?;
        // user, nice, system, idle, iowait, irq, softirq and steal. The guest times are part of user.
        let fields = stat.lines().next()?.split_whitespace().skip(1).take(8);
        let system: Vec<u64> = fields.map(number).collect::<Option<_>>()?;
        let process = fs::read_to_string("/proc/self/stat").ok()?;
        // The name of the program is in parentheses. The user and system times are fields 14 and 15.
        let process: Vec<&str> = process.rsplit(')').next()?.split_whitespace().collect();
        Some(Self {
            all: system.iter().sum(),
            idle: system.get(3)? + system.get(4)?,
            own: number(process.get(11)?)? + number(process.get(12)?)?,
        })
    }

    /// Part of the machine used by other programs since `start`, in percent of all the processors.
    fn others_percent(self, start: Self) -> f64 {
        let all = self.all.saturating_sub(start.all).max(1);
        let used = all.saturating_sub(self.idle.saturating_sub(start.idle));
        let others = used.saturating_sub(self.own.saturating_sub(start.own));
        others as f64 * 100.0 / all as f64
    }
}

fn environment(settings: &BlockSettings, processors: NonZeroUsize) -> String {
    let changes = command(
        "git",
        &[&["status", "--porcelain", "--"], &SORT_CODE[..]].concat(),
    );
    let governor = "/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor";
    let fields = [
        ("commit", command("git", &["rev-parse", "HEAD"])),
        ("changes_in_sort_code", changes),
        ("compiler", command("rustc", &["--version"])),
        (
            "profile",
            if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }
            .to_string(),
        ),
        ("os", command("uname", &["-sr"])),
        ("cpu", file_value("/proc/cpuinfo", "model name")),
        ("cores_per_socket", file_value("/proc/cpuinfo", "cpu cores")),
        ("logical_processors", processors.to_string()),
        ("memory", file_value("/proc/meminfo", "MemTotal")),
        ("governor", file_value(governor, "")),
        ("load_before", file_value("/proc/loadavg", "")),
        ("warmups", WARMUPS.to_string()),
        ("repetitions", REPETITIONS.to_string()),
        ("order_seed", SEED.to_string()),
        ("settings", format!("{settings:?}")),
    ];
    // The Debug format of these ASCII strings is also a JSON string.
    let fields = fields.map(|(name, value)| format!("\"{name}\":{value:?}"));
    format!("{{{}}}", fields.join(","))
}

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
            let others = start.zip(ProcessorTime::now());
            let others = others.map_or(f64::NAN, |(start, end)| end.others_percent(start));
            // JSON has no NaN.
            let load = if others.is_nan() {
                "null".to_string()
            } else {
                format!("{others:.1}")
            };
            writeln!(
                file,
                "{{\"input\":\"{name}\",\"count\":{count},\"other_programs_percent\":{load}}}"
            )?;
            eprintln!("{name}, {count} keys: other programs used {others:.1}% of the machine");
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
    let load = file_value("/proc/loadavg", "");
    writeln!(file, "{{\"load_after\":{load:?}}}")?;
    Ok(())
}
