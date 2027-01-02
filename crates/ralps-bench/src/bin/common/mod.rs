//! Inputs, settings and description of the machine that the measurement programs share.

// Each program compiles its own copy and can leave a function unused.
#![allow(dead_code)]

use std::error::Error;
use std::fs;
use std::num::NonZeroUsize;
use std::process::Command;

use ralps_bench::{
    matrix_distributions, matrix_workers, Distribution, GeneratedKey, Order, Sorter,
};
use ralps_core::{BlockSettings, CostModel, Fallback, MemoryBudget, SortParameters};

pub const WARMUPS: usize = 3;
pub const REPETITIONS: usize = 10;
pub const SEED: u64 = 42;
/// Paths of the code that is measured.
const SORT_CODE: [&str; 5] = [
    "Cargo.toml",
    "Cargo.lock",
    "crates/ralps-core",
    "crates/ralps-cpu",
    "crates/ralps-gpu",
];

pub fn inputs() -> [(&'static str, Distribution<u64>, Order); 6] {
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

/// The 13 inputs of the matrices of P11 for one key type: the eleven distributions in generated order, then sorted
/// and reverse uniform keys.
pub fn matrix_inputs<K: GeneratedKey>(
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

/// The same settings for every number of workers, so that every sorter does the same recursion.
pub fn settings(processors: NonZeroUsize) -> Result<BlockSettings, Box<dyn Error>> {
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
        detect_presorted: false,
        standard_max_keys: 0,
        sampled_splitters: false,
    })
}

/// Keys of a GPU global leaf with `--remedies` (P13.4): four times the leaf capacity of the Intel UHD, not tuned.
pub const REMEDY_GLOBAL_LEAF_KEYS: usize = 16_384;

/// `settings` with the CPU remedies that P13.5 measures together: the presortedness check of P13.1 and the standard
/// sort up to the size measured by P13.2. The sample grid of P13.3 is left out, because it made the recursion slower.
pub fn with_remedies(settings: BlockSettings) -> BlockSettings {
    BlockSettings {
        detect_presorted: true,
        standard_max_keys: ralps_cpu::MEASURED_STANDARD_MAX_KEYS,
        ..settings
    }
}

/// The sorters of the matrices: `std`, the sequential recursion and the parallel recursion with each number of
/// workers of `matrix_workers`. With `rayon`, the parallel standard sort of Rayon follows with the same numbers of
/// workers (P13.6), then with `samplesort` the samplesort (P14.3), so the earlier sorters keep their place.
pub fn matrix_sorters(processors: NonZeroUsize, rayon: bool, samplesort: bool) -> Vec<Sorter> {
    let workers = matrix_workers(processors);
    let mut sorters = vec![Sorter::Reference, Sorter::Sequential];
    sorters.extend(workers.iter().copied().map(Sorter::Parallel));
    if rayon {
        sorters.extend(workers.iter().copied().map(Sorter::Rayon));
    }
    if samplesort {
        sorters.extend(workers.into_iter().map(Sorter::Samplesort));
    }
    sorters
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

/// Attempts of one input under `--max-other-load` before it is recorded as disturbed (P14.3).
pub const LOAD_ATTEMPTS: usize = 10;

/// `--max-other-load P` at the front of `arguments`: the largest part of the machine, in percent, that other
/// programs may use during the measurement of an input, or `None` without the flag.
pub fn max_other_load(
    arguments: &mut std::iter::Peekable<impl Iterator<Item = String>>,
) -> Result<Option<f64>, String> {
    if arguments
        .next_if(|argument| argument == "--max-other-load")
        .is_none()
    {
        return Ok(None);
    }
    let value = arguments
        .next()
        .ok_or("--max-other-load needs a percentage")?;
    match value.parse::<f64>() {
        Ok(limit) if (0.0..100.0).contains(&limit) => Ok(Some(limit)),
        _ => Err(format!(
            "--max-other-load {value}: not a percentage from 0 to 100"
        )),
    }
}

/// Whether `load`, a value of [`ProcessorTime::others_since`], is above `limit`. An unknown load or no limit is
/// never above.
pub fn over_load(load: &str, limit: Option<f64>) -> bool {
    match (limit, load.parse::<f64>()) {
        (Some(limit), Ok(load)) => load > limit,
        _ => false,
    }
}

/// What to do with one measured attempt of an input under `--max-other-load`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadDecision {
    /// Keep the attempt: it is below the limit, or its measurement failed and the failure must be reported.
    Keep,
    /// Discard the attempt and measure the input again.
    Retry,
    /// Record the input as disturbed, without timing: the last attempt is still above the limit.
    Disturbed,
}

/// The decision for attempt `attempt` (from 1) whose measurement succeeded or not and saw `load`. A failed
/// measurement is always kept, whatever the load, so that no error is hidden by a retry (P14.3).
pub fn load_decision(
    measured: bool,
    attempt: usize,
    load: &str,
    limit: Option<f64>,
) -> LoadDecision {
    if !measured || !over_load(load, limit) {
        LoadDecision::Keep
    } else if attempt < LOAD_ATTEMPTS {
        LoadDecision::Retry
    } else {
        LoadDecision::Disturbed
    }
}

/// Processor time since the start of the system, in clock ticks.
#[derive(Clone, Copy)]
pub struct ProcessorTime {
    /// Every processor, idle or not.
    all: u64,
    idle: u64,
    /// This program, with all its threads.
    own: u64,
}

impl ProcessorTime {
    /// `None` when the system does not have the Linux files.
    pub fn now() -> Option<Self> {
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

    /// Part of the machine used by other programs since `start`, in percent of all the processors, as a
    /// JSON value. It is null when it is unknown.
    pub fn others_since(start: Option<Self>) -> String {
        let Some((start, end)) = start.zip(Self::now()) else {
            return "null".to_string();
        };
        let all = end.all.saturating_sub(start.all).max(1);
        let used = all.saturating_sub(end.idle.saturating_sub(start.idle));
        let others = used.saturating_sub(end.own.saturating_sub(start.own));
        format!("{:.1}", others as f64 * 100.0 / all as f64)
    }
}

pub fn environment(settings: &BlockSettings, processors: NonZeroUsize) -> String {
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
