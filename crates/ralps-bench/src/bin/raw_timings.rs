//! Captures raw timings and the hardware of P11.4 (BENCHMARKS.md): one line per measured repetition with every field
//! that the protocol asks for, and the machine, the build and the GPU on the header lines.
//!
//! Usage: `raw_timings [--max-other-load P] [--rayon] [--samplesort] [--remedies] OUTPUT [KEYS...]`
//!
//! `--max-other-load P` measures an input again when other programs used more than P % of the machine during its
//! measurement, up to `LOAD_ATTEMPTS` times; each discarded attempt is a line with `discarded_attempt`, and an input
//! that stays above P is a line with `disturbed` and no timing (P14.3). A failed measurement is reported as a failure,
//! whatever the load, and never measured again.
//! `--rayon` adds `par_sort_unstable_by` of Rayon with 1, 2, 4, 8 and all the logical processors after the other
//! sorters, as the parallel standard sort (P13.6).
//! `--samplesort` adds the samplesort of `ralps-cpu` with the same numbers of workers after them (P14.3).
//! `--remedies` turns on the remedies of P13.1 and P13.2 in every recursion (P13.5); the settings line records them.
//!
//! The sorters are `std`, the sequential recursion and the parallel recursion with 1, 2, 4, 8 and all the logical
//! processors. The inputs are the thirteen of the matrices of P11, for u64 and f64 keys. The sizes default to
//! 1,000,000 keys. An input whose estimated need leaves less than 3 GiB to the system does not run and is recorded as
//! not run.
//!
//! The file OUTPUT must not exist. Its lines are JSON objects:
//! - the environment (commit, compiler, OS, settings), then the hardware and the build;
//! - for each input: its manifest, the passes of its first split, its recursion per sorter, the processor time of
//!   other programs, its peak resident memory and energy, then one line per sorter and repetition.
//!
//! After the run the program reads OUTPUT again and checks that each repetition line has every field, that every
//! output was valid, that no line is missing and that at least one input was measured. It exits with status 1 when
//! a measurement or this check fails.

use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;
use std::thread;

use ralps_bench::{
    available_bytes, host_bytes_per_key_byte, host_run_fits, json_string, measure, missing_fields,
    peak_resident_bytes, read_caches, read_drm_cards, read_energy, reset_peak_resident,
    time_root_split, CpuTopology, GeneratedKey, InputSpec, RawTiming, Reading, Sorter, BUILD,
    RAW_TIMING_FIELDS,
};
use ralps_core::{BlockSettings, SortKey};

mod common;

use common::{
    environment, load_decision, matrix_inputs, matrix_sorters, max_other_load, settings,
    with_remedies, LoadDecision, ProcessorTime, REPETITIONS, SEED, WARMUPS,
};

const USAGE: &str =
    "usage: raw_timings [--max-other-load P] [--rayon] [--samplesort] [--remedies] OUTPUT [KEYS...]";
const ENERGY: &str = "/sys/class/powercap/intel-rapl:0/energy_uj";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("raw_timings: {error}");
            ExitCode::FAILURE
        }
    }
}

fn read(path: &str) -> Option<String> {
    fs::read_to_string(path).ok()
}

fn number(path: &str) -> String {
    read(path)
        .and_then(|text| text.trim().parse::<u64>().ok())
        .map_or("null".to_string(), |value| value.to_string())
}

/// The adapters of wgpu, with the `gpu` feature.
#[cfg(feature = "gpu")]
fn adapters() -> String {
    match ralps_gpu::vulkan_adapters() {
        Ok((_instance, adapters)) => {
            let summaries: Vec<String> = adapters
                .iter()
                .map(|adapter| {
                    let summary = ralps_gpu::AdapterSummary::of_adapter(adapter);
                    format!(
                        "{{\"name\":{},\"kind\":{},\"driver\":{},\"driver_info\":{},\"shader_int64\":{},\
                         \"max_buffer_size\":{},\"max_storage_buffer_binding_size\":{}}}",
                        json_string(&summary.name),
                        json_string(&format!("{:?}", summary.kind)),
                        json_string(&summary.driver),
                        json_string(&summary.driver_info),
                        summary.shader_int64,
                        summary.max_buffer_size,
                        summary.max_storage_buffer_binding_size,
                    )
                })
                .collect();
            format!("{{\"value\":[{}]}}", summaries.join(","))
        }
        Err(error) => Reading::<u64>::Unavailable(error.to_string()).json(),
    }
}

#[cfg(not(feature = "gpu"))]
fn adapters() -> String {
    Reading::<u64>::Unavailable("built without the gpu feature".to_string()).json()
}

fn hardware_line() -> String {
    let topology = read("/proc/cpuinfo")
        .as_deref()
        .and_then(CpuTopology::parse)
        .map_or("null".to_string(), |topology| topology.json());
    let caches: Vec<String> = read_caches(Path::new("/sys/devices/system/cpu/cpu0/cache"))
        .iter()
        .map(|cache| cache.json())
        .collect();
    let cards: Vec<String> = read_drm_cards(Path::new("/sys/class/drm"))
        .iter()
        .map(|card| card.json())
        .collect();
    let memory = read("/proc/meminfo")
        .as_deref()
        .and_then(|text| {
            let line = text
                .lines()
                .find_map(|line| line.strip_prefix("MemTotal:"))?;
            line.trim()
                .strip_suffix("kB")?
                .trim()
                .parse::<u64>()
                .ok()?
                .checked_mul(1024)
        })
        .map_or("null".to_string(), |bytes| bytes.to_string());
    let governor = read("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
        .map_or("null".to_string(), |text| json_string(text.trim()));
    format!(
        "{{\"hardware\":{{\"cpu\":{topology},\"caches_of_cpu0\":[{}],\"memory_bytes\":{memory},\
         \"governor\":{governor},\"max_frequency_khz\":{},\"base_frequency_khz\":{},\"drm_cards\":[{}],\
         \"wgpu_adapters\":{},\"energy_counter\":{}}},\"build\":{}}}",
        caches.join(","),
        number("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq"),
        number("/sys/devices/system/cpu/cpu0/cpufreq/base_frequency"),
        cards.join(","),
        adapters(),
        read_energy(Path::new(ENERGY)).json(),
        BUILD.json(),
    )
}

fn workers(sorter: Sorter) -> usize {
    match sorter {
        Sorter::Parallel(workers) | Sorter::Rayon(workers) | Sorter::Samplesort(workers) => {
            workers.get()
        }
        Sorter::Reference | Sorter::Sequential => 1,
    }
}

struct Capture<'a> {
    file: File,
    settings: &'a BlockSettings,
    sorters: Vec<Sorter>,
    per_key_byte: u64,
    /// `--max-other-load`.
    max_load: Option<f64>,
    /// Inputs left out because other programs stayed above `max_load`.
    disturbed: usize,
    /// Repetition lines that the file must hold.
    expected_lines: usize,
    failures: usize,
}

impl Capture<'_> {
    fn key_type<K: GeneratedKey + SortKey>(
        &mut self,
        sizes: &[usize],
        (low, high, large): (K, K, K),
    ) -> Result<(), Box<dyn Error>> {
        for &count in sizes {
            for (name, distribution, order) in matrix_inputs(low, high, large) {
                let available = read("/proc/meminfo").as_deref().and_then(available_bytes);
                if let Err(reason) =
                    host_run_fits(available, count, size_of::<K>(), self.per_key_byte)
                {
                    writeln!(
                        self.file,
                        "{{\"input\":\"{name}\",\"dtype\":\"{}\",\"n\":{count},\"not_run\":{}}}",
                        K::NAME,
                        json_string(&format!("{reason:?}")),
                    )?;
                    eprintln!("{} {name}, {count} keys: not run, {reason:?}", K::NAME);
                    continue;
                }
                let spec = InputSpec {
                    distribution,
                    order,
                    count,
                    seed: SEED,
                };
                let input = spec.build()?;
                let prefix = format!(
                    "\"input\":\"{name}\",\"dtype\":\"{}\",\"n\":{count}",
                    K::NAME
                );
                writeln!(
                    self.file,
                    "{{{prefix},\"manifest\":{}}}",
                    input.manifest_line()
                )?;
                for _ in 0..REPETITIONS {
                    let split = time_root_split(input.keys(), self.settings)?;
                    writeln!(
                        self.file,
                        "{{{prefix},\"root_split\":{{\"total_ns\":{},\"bounds_ns\":{},\"count_ns\":{},\
                         \"count_passes\":{},\"scatter_ns\":{}}}}}",
                        split.total_ns, split.bounds_ns, split.count_ns, split.count_passes, split.scatter_ns,
                    )?;
                }
                let mut attempt = 1;
                let (reset, before, energy_before, measured, load) = loop {
                    // The peak and the energy cover the warmups, the measured repetitions and the checks of all the
                    // sorters of this input, in its kept attempt.
                    let reset = reset_peak_resident().map_err(|error| error.to_string());
                    // Right after the reset the peak is the resident memory of the process before the measurement.
                    let before = read("/proc/self/status")
                        .as_deref()
                        .and_then(peak_resident_bytes);
                    let energy_before = read_energy(Path::new(ENERGY));
                    let start = ProcessorTime::now();
                    let measured = measure(
                        input.keys(),
                        self.settings,
                        &self.sorters,
                        WARMUPS,
                        REPETITIONS,
                        SEED,
                    );
                    let load = ProcessorTime::others_since(start);
                    if load_decision(measured.is_ok(), attempt, &load, self.max_load)
                        == LoadDecision::Retry
                    {
                        writeln!(
                        self.file,
                        "{{{prefix},\"discarded_attempt\":{attempt},\"other_programs_percent\":{load}}}"
                    )?;
                        eprintln!(
                        "{} {name}, {count} keys: attempt {attempt} discarded, other programs used {load}%",
                        K::NAME
                    );
                        attempt += 1;
                        continue;
                    }
                    break (reset, before, energy_before, measured, load);
                };
                if load_decision(measured.is_ok(), attempt, &load, self.max_load)
                    == LoadDecision::Disturbed
                {
                    writeln!(
                        self.file,
                        "{{{prefix},\"disturbed\":{{\"attempts\":{attempt},\"other_programs_percent\":{load}}}}}"
                    )?;
                    eprintln!(
                        "{} {name}, {count} keys: disturbed, other programs used {load}% in attempt {attempt}",
                        K::NAME
                    );
                    self.disturbed += 1;
                    continue;
                }
                let peak = match &reset {
                    Ok(()) => read("/proc/self/status")
                        .as_deref()
                        .and_then(peak_resident_bytes),
                    Err(_) => None,
                };
                let energy = match (energy_before, read_energy(Path::new(ENERGY))) {
                    (Reading::Value(before), Reading::Value(after)) => {
                        match after.checked_sub(before) {
                            Some(used) => Reading::Value(used),
                            None => Reading::Unavailable("the counter wrapped".to_string()),
                        }
                    }
                    (Reading::Unavailable(reason), _) | (_, Reading::Unavailable(reason)) => {
                        Reading::Unavailable(reason)
                    }
                };
                let peak_reason = match reset {
                    Ok(()) => "null".to_string(),
                    Err(error) => json_string(&format!("the peak cannot be reset: {error}")),
                };
                writeln!(
                    self.file,
                    "{{{prefix},\"other_programs_percent\":{load},\"resident_before_bytes\":{},\"peak_bytes\":{},\
                     \"peak_reason\":{peak_reason},\"energy_uj\":{}}}",
                    before.map_or("null".to_string(), |bytes| bytes.to_string()),
                    peak.map_or("null".to_string(), |bytes| bytes.to_string()),
                    energy.json(),
                )?;
                let results = match measured {
                    Ok(results) => results,
                    Err(error) => {
                        self.failures += 1;
                        writeln!(
                            self.file,
                            "{{{prefix},\"error\":{}}}",
                            json_string(&error.to_string())
                        )?;
                        eprintln!("{} {name}, {count} keys: FAILED, {error}", K::NAME);
                        continue;
                    }
                };
                for result in &results {
                    writeln!(
                        self.file,
                        "{{{prefix},\"sorter\":\"{}\",\"recursion\":{{\"splits\":{},\"leaves\":{},\
                         \"largest_sorted_leaf\":{}}}}}",
                        result.sorter, result.splits, result.leaves, result.largest_sorted_leaf,
                    )?;
                    let sorter = result.sorter.to_string();
                    for (repetition, &elapsed_ns) in result.elapsed_ns.iter().enumerate() {
                        let timing = RawTiming {
                            input: name,
                            dtype: K::NAME,
                            n: count,
                            seed: SEED,
                            sha256: input.sha256(),
                            sorter: &sorter,
                            workers: workers(result.sorter),
                            repetition,
                            elapsed_ns,
                            peak_bytes: peak,
                            // `measure` returns only when every output had the bits of the reference sort.
                            valid: true,
                        };
                        writeln!(self.file, "{}", timing.json())?;
                    }
                }
                self.expected_lines += self.sorters.len() * REPETITIONS;
                eprintln!(
                    "{} {name}, {count} keys: other programs used {load}% of the machine",
                    K::NAME
                );
            }
        }
        Ok(())
    }
}

/// Check the repetition lines of `path`: every field, valid outputs and `expected` lines. The problems, or none.
fn check_file(path: &str, expected: usize) -> Result<Vec<String>, Box<dyn Error>> {
    let mut problems = Vec::new();
    let mut lines = 0;
    for (number, line) in fs::read_to_string(path)?.lines().enumerate() {
        if !line.contains("\"repetition\":") {
            continue;
        }
        lines += 1;
        let missing = missing_fields(line, &RAW_TIMING_FIELDS);
        if !missing.is_empty() {
            problems.push(format!("line {}: missing {missing:?}", number + 1));
        }
        if !line.contains("\"valid\":true") {
            problems.push(format!("line {}: invalid output", number + 1));
        }
    }
    if lines != expected {
        problems.push(format!("{lines} repetition lines, {expected} expected"));
    }
    // A run where every input was refused measured nothing, which is not a result.
    if expected == 0 {
        problems.push("no input was measured".to_string());
    }
    Ok(problems)
}

fn run() -> Result<ExitCode, Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1).peekable();
    let max_load = max_other_load(&mut arguments)?;
    let rayon = arguments
        .next_if(|argument| argument == "--rayon")
        .is_some();
    let samplesort = arguments
        .next_if(|argument| argument == "--samplesort")
        .is_some();
    let remedies = arguments
        .next_if(|argument| argument == "--remedies")
        .is_some();
    let path = arguments.next().ok_or(USAGE)?;
    let mut sizes = arguments
        .map(|size| size.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    if sizes.is_empty() {
        sizes = vec![1_000_000];
    }
    let processors = thread::available_parallelism()?;
    let mut settings = settings(processors)?;
    if remedies {
        settings = with_remedies(settings);
    }
    let sorters = matrix_sorters(processors, rayon, samplesort);

    // `create_new` never replaces earlier results.
    let mut file = File::create_new(&path)?;
    writeln!(file, "{}", environment(&settings, processors))?;
    writeln!(file, "{}", hardware_line())?;
    let arenas = std::env::var("MALLOC_ARENA_MAX").ok();
    let per_key_byte = host_bytes_per_key_byte(arenas.as_deref());
    writeln!(
        file,
        "{{\"malloc_arena_max\":{},\"host_bytes_per_key_byte\":{per_key_byte}}}",
        arenas.as_deref().map_or("null".to_string(), json_string),
    )?;
    let mut capture = Capture {
        file,
        settings: &settings,
        sorters,
        per_key_byte,
        max_load,
        disturbed: 0,
        expected_lines: 0,
        failures: 0,
    };
    capture.key_type(&sizes, (0_u64, u64::MAX, 1_000_000))?;
    capture.key_type(&sizes, (f64::MIN, f64::MAX, 1e6))?;
    capture.file.flush()?;
    let problems = check_file(&path, capture.expected_lines)?;
    for problem in &problems {
        eprintln!("raw_timings: {problem}");
    }
    println!(
        "{} repetition lines checked, {} problems, {} failed measurements, {} disturbed inputs",
        capture.expected_lines,
        problems.len(),
        capture.failures,
        capture.disturbed
    );
    if capture.failures > 0 || !problems.is_empty() {
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}
