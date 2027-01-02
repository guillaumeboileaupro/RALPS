//! Computes the uncertainty of raw timings (P11.5, BENCHMARKS.md).
//!
//! Usage: `uncertainty RAW OUTPUT`
//!
//! RAW is a file of the program `raw_timings`. Its repetitions are grouped in cells: one key type, input, sorter and
//! number of workers. For each cell the program writes the median, the quartiles and a 95 % interval of order
//! statistics of the median; for each sorter other than `std`, the speedup over `std` on the same input, its 95 %
//! percentile bootstrap interval (10,000 resamples, seed 42) and a verdict: faster, slower or undecided. When RAW
//! has the parallel standard sort of Rayon (`raw_timings --rayon`, P13.6), each parallel recursion also gets its
//! speedup over Rayon with as many workers, with its interval and verdict, in the fields that start with `rayon_`;
//! so does each samplesort (`raw_timings --samplesort`, P14.3).
//!
//! The file OUTPUT must not exist. Its first line names the source, its commit and the method; then one line per
//! cell. A repetition line is a JSON object with a `repetition` key. The program exits with status 1 when:
//! - a line is not a JSON object, or a repetition line cannot be read;
//! - an output was invalid;
//! - RAW declares no number of repetitions, or the repetitions of a cell are not 0 to that number - 1, once each;
//! - an input lacks a sorter that another input has, or has no `std` baseline;
//! - an interval cannot be computed;
//! - RAW has no repetition.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::Write;
use std::process::ExitCode;

use ralps_bench::{
    json_string, median_interval, quartiles, speedup_interval, top_level_fields, MedianInterval,
    RawTiming, SpeedupInterval, Verdict, BOOTSTRAP_RESAMPLES, CONFIDENCE,
};

const USAGE: &str = "usage: uncertainty RAW OUTPUT";
const BASELINE: &str = "std";
/// Prefixes of the sorters that the speedup over Rayon is computed for, and of the Rayon sorters.
const OVER_RAYON: [&str; 2] = ["parallel-", "samplesort-"];
const RAYON: &str = "rayon-";
const SEED: u64 = 42;

/// One key type, input, sorter and number of workers.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CellKey {
    dtype: String,
    input: String,
    sha256: String,
    sorter: String,
    workers: usize,
}

#[derive(Default)]
struct Cell {
    /// Position of the first repetition in RAW, to keep the order of the file.
    first_line: usize,
    /// Elapsed time by repetition index.
    times: BTreeMap<usize, u64>,
    duplicates: usize,
}

struct Report {
    cells: BTreeMap<CellKey, Cell>,
    problems: Vec<String>,
    source_commit: Option<String>,
    /// The `repetitions` of the environment line of `raw_timings`.
    declared: Option<usize>,
}

fn read_raw(text: &str) -> Report {
    let mut report = Report {
        cells: BTreeMap::new(),
        problems: Vec::new(),
        source_commit: None,
        declared: None,
    };
    for (number, line) in text.lines().enumerate() {
        let Some(fields) = top_level_fields(line) else {
            report
                .problems
                .push(format!("line {}: not a JSON object", number + 1));
            continue;
        };
        let field = |name: &str| {
            let (_, value) = fields.iter().find(|(key, _)| *key == name)?;
            Some(value.trim_matches('"'))
        };
        if report.source_commit.is_none() {
            report.source_commit = field("commit").map(str::to_string);
        }
        if report.declared.is_none() {
            report.declared = field("repetitions").and_then(|count| count.parse().ok());
        }
        // The key, not the text: spaces around the colon are valid JSON.
        if field("repetition").is_none() {
            continue;
        }
        let Some(timing) = RawTiming::parse(line) else {
            report
                .problems
                .push(format!("line {}: not a raw timing", number + 1));
            continue;
        };
        if !timing.valid {
            report
                .problems
                .push(format!("line {}: invalid output", number + 1));
        }
        let key = CellKey {
            dtype: timing.dtype.to_string(),
            input: timing.input.to_string(),
            sha256: timing.sha256.to_string(),
            sorter: timing.sorter.to_string(),
            workers: timing.workers,
        };
        let cell = report.cells.entry(key).or_insert_with(|| Cell {
            first_line: number,
            ..Cell::default()
        });
        if cell
            .times
            .insert(timing.repetition, timing.elapsed_ns)
            .is_some()
        {
            cell.duplicates += 1;
        }
    }
    report
}

/// One line of OUTPUT, or the problem of the cell.
/// Verdicts of one cell: over `std`, and over Rayon with as many workers.
type Verdicts = (Option<Verdict>, Option<Verdict>);

fn cell_line(
    key: &CellKey,
    cell: &Cell,
    baseline: Option<&Cell>,
    rayon: Option<&Cell>,
    declared: usize,
) -> Result<(String, Verdicts, f64), String> {
    let name = format!("{} {} {}", key.dtype, key.input, key.sorter);
    // A capture that lost its last repetitions still has 0 to n - 1, so the count comes from the header.
    let complete = cell.times.keys().copied().eq(0..declared);
    if cell.duplicates > 0 || !complete {
        let count = cell.times.len() + cell.duplicates;
        return Err(format!(
            "{name}: {count} repetitions, not 0 to {declared} - 1 once each"
        ));
    }
    let times: Vec<u64> = cell.times.values().copied().collect();
    let interval =
        median_interval(&times, CONFIDENCE).map_err(|error| format!("{name}: {error}"))?;
    let [first, _, third] = quartiles(&times).ok_or(format!("{name}: no value"))?;
    let half_width = relative_half_width(&interval);
    let mut line = format!(
        "{{\"dtype\":{},\"input\":{},\"sha256\":{},\"sorter\":{},\"workers\":{},\"repetitions\":{},\
         \"median_ns\":{},\"q1_ns\":{first},\"q3_ns\":{third},\"median_low_ns\":{},\"median_high_ns\":{},\
         \"median_rank\":{},\"coverage\":{:.6},\"relative_half_width\":{half_width:.6}",
        json_string(&key.dtype),
        json_string(&key.input),
        json_string(&key.sha256),
        json_string(&key.sorter),
        key.workers,
        times.len(),
        interval.median,
        interval.low,
        interval.high,
        interval.rank,
        interval.coverage,
    );
    let mut verdict = None;
    if key.sorter != BASELINE {
        let baseline = baseline.ok_or(format!("{name}: no {BASELINE} baseline"))?;
        let base_times: Vec<u64> = baseline.times.values().copied().collect();
        let speedup = speedup_interval(&base_times, &times, CONFIDENCE, BOOTSTRAP_RESAMPLES, SEED)
            .map_err(|error| format!("{name}: {error}"))?;
        verdict = Some(speedup.verdict());
        write_speedup(&mut line, "", &speedup);
    }
    let mut over_rayon = None;
    if let Some(rayon) = rayon {
        let base_times: Vec<u64> = rayon.times.values().copied().collect();
        let speedup = speedup_interval(&base_times, &times, CONFIDENCE, BOOTSTRAP_RESAMPLES, SEED)
            .map_err(|error| format!("{name} over Rayon: {error}"))?;
        over_rayon = Some(speedup.verdict());
        write_speedup(&mut line, "rayon_", &speedup);
    }
    line.push('}');
    Ok((line, (verdict, over_rayon), half_width))
}

/// Key type, input and SHA-256 of an input.
type InputKey<'a> = (&'a str, &'a str, &'a str);
/// Sorter and number of workers.
type SorterKey<'a> = (&'a str, usize);

/// The sorters that an input lacks while another input has them.
fn missing_sorters(cells: &BTreeMap<CellKey, Cell>) -> Vec<String> {
    let mut sorters_of: BTreeMap<InputKey, BTreeSet<SorterKey>> = BTreeMap::new();
    for key in cells.keys() {
        sorters_of
            .entry((&key.dtype, &key.input, &key.sha256))
            .or_default()
            .insert((&key.sorter, key.workers));
    }
    let all: BTreeSet<SorterKey> = sorters_of.values().flatten().copied().collect();
    let mut problems = Vec::new();
    for ((dtype, input, _), sorters) in &sorters_of {
        for (sorter, workers) in all.difference(sorters) {
            problems.push(format!(
                "{dtype} {input}: no {sorter} with {workers} workers"
            ));
        }
    }
    problems
}

/// Half the width of the interval of the median, relative to the median.
fn relative_half_width(interval: &MedianInterval) -> f64 {
    if interval.median > 0.0 {
        (interval.high - interval.low) as f64 / (2.0 * interval.median)
    } else {
        0.0
    }
}

fn write_speedup(line: &mut String, prefix: &str, speedup: &SpeedupInterval) {
    let _ = write!(
        line,
        ",\"{prefix}speedup\":{:.6},\"{prefix}speedup_low\":{:.6},\"{prefix}speedup_high\":{:.6},\
         \"{prefix}verdict\":\"{}\"",
        speedup.speedup,
        speedup.low,
        speedup.high,
        speedup.verdict(),
    );
}

/// The median of values that are not empty.
fn median(values: &mut [f64]) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle]
    } else {
        (values[middle - 1] + values[middle]) / 2.0
    }
}

fn run() -> Result<ExitCode, Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let (Some(raw), Some(output), None) = (arguments.next(), arguments.next(), arguments.next())
    else {
        return Err(USAGE.into());
    };
    let mut report = read_raw(&fs::read_to_string(&raw)?);
    // `create_new` never replaces earlier results.
    let mut file = File::create_new(&output)?;
    writeln!(
        file,
        "{{\"source\":{},\"source_commit\":{},\"level\":{CONFIDENCE},\"median_interval\":\"order statistics\",\
         \"speedup_interval\":\"percentile bootstrap of the ratio of medians\",\"resamples\":{BOOTSTRAP_RESAMPLES},\
         \"seed\":{SEED},\"baseline\":\"{BASELINE}\"}}",
        json_string(&raw),
        report.source_commit.as_deref().map_or("null".to_string(), json_string),
    )?;
    let mut order: Vec<(&CellKey, &Cell)> = report.cells.iter().collect();
    order.sort_by_key(|(_, cell)| cell.first_line);
    // Verdicts by key type and sorter: faster, slower, undecided.
    let mut verdicts: BTreeMap<(String, String), [usize; 3]> = BTreeMap::new();
    let mut rayon_verdicts: BTreeMap<(String, String), [usize; 3]> = BTreeMap::new();
    let mut half_widths = Vec::new();
    let mut problems = Vec::new();
    let declared = report.declared.unwrap_or_else(|| {
        problems.push("no declared number of repetitions".to_string());
        0
    });
    problems.extend(missing_sorters(&report.cells));
    for (key, cell) in &order {
        let baseline_key = CellKey {
            sorter: BASELINE.to_string(),
            workers: 1,
            ..(*key).clone()
        };
        let workers = OVER_RAYON
            .iter()
            .find_map(|prefix| key.sorter.strip_prefix(prefix));
        let rayon = match workers {
            Some(workers) => report.cells.get(&CellKey {
                sorter: format!("{RAYON}{workers}"),
                ..(*key).clone()
            }),
            None => None,
        };
        match cell_line(key, cell, report.cells.get(&baseline_key), rayon, declared) {
            Ok((line, (verdict, over_rayon), half_width)) => {
                writeln!(file, "{line}")?;
                half_widths.push(half_width);
                for (tally, verdict) in
                    [(&mut verdicts, verdict), (&mut rayon_verdicts, over_rayon)]
                {
                    if let Some(verdict) = verdict {
                        let counts = tally
                            .entry((key.dtype.clone(), key.sorter.clone()))
                            .or_default();
                        counts[verdict as usize] += 1;
                    }
                }
            }
            Err(problem) => problems.push(problem),
        }
    }
    report.problems.extend(problems);
    if report.cells.is_empty() {
        report
            .problems
            .push("no repetition in the raw file".to_string());
    }
    println!("{} cells from {raw}", report.cells.len());
    if !half_widths.is_empty() {
        let largest = half_widths.iter().copied().fold(0.0, f64::max);
        println!(
            "half width of the 95 % interval of the median, relative to the median: median {:.4}, largest {largest:.4}",
            median(&mut half_widths),
        );
    }
    println!("speedup over {BASELINE}, by key type and sorter: faster / slower / undecided");
    for ((dtype, sorter), [faster, slower, undecided]) in &verdicts {
        println!("  {dtype} {sorter:<12} {faster:>2} / {slower:>2} / {undecided:>2}");
    }
    if !rayon_verdicts.is_empty() {
        println!("speedup over Rayon with as many workers: faster / slower / undecided");
        for ((dtype, sorter), [faster, slower, undecided]) in &rayon_verdicts {
            println!("  {dtype} {sorter:<12} {faster:>2} / {slower:>2} / {undecided:>2}");
        }
    }
    for problem in &report.problems {
        println!("problem: {problem}");
    }
    println!("{} problems", report.problems.len());
    Ok(if report.problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("uncertainty: {error}");
            ExitCode::FAILURE
        }
    }
}
