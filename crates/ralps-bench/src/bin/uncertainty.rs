//! Computes the uncertainty of raw timings (P11.5, BENCHMARKS.md).
//!
//! Usage: `uncertainty RAW OUTPUT`
//!
//! RAW is a file of the program `raw_timings`. Its repetitions are grouped in cells: one key type, input, sorter and
//! number of workers. For each cell the program writes the median, the quartiles and a 95 % interval of order
//! statistics of the median; for each sorter other than `std`, the speedup over `std` on the same input, its 95 %
//! percentile bootstrap interval (10,000 resamples, seed 42) and a verdict: faster, slower or undecided.
//!
//! The file OUTPUT must not exist. Its first line names the source, its commit and the method; then one line per
//! cell. The program exits with status 1 when a repetition line cannot be read, an output was invalid, the
//! repetitions of a cell are not 0, 1, 2... once each, a cell has no `std` baseline, an interval cannot be computed
//! or RAW has no repetition.

use std::collections::BTreeMap;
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
}

fn read_raw(text: &str) -> Report {
    let mut report = Report {
        cells: BTreeMap::new(),
        problems: Vec::new(),
        source_commit: None,
    };
    for (number, line) in text.lines().enumerate() {
        if report.source_commit.is_none() {
            report.source_commit = top_level_fields(line).and_then(|fields| {
                let (_, commit) = fields.into_iter().find(|(key, _)| *key == "commit")?;
                Some(commit.trim_matches('"').to_string())
            });
        }
        if !line.contains("\"repetition\":") {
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
fn cell_line(
    key: &CellKey,
    cell: &Cell,
    baseline: Option<&Cell>,
) -> Result<(String, Option<Verdict>, f64), String> {
    let name = format!("{} {} {}", key.dtype, key.input, key.sorter);
    let complete = cell.times.keys().copied().eq(0..cell.times.len());
    if cell.duplicates > 0 || !complete {
        return Err(format!("{name}: repetitions are not 0 to n - 1 once each"));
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
        write_speedup(&mut line, &speedup);
    }
    line.push('}');
    Ok((line, verdict, half_width))
}

/// Half the width of the interval of the median, relative to the median.
fn relative_half_width(interval: &MedianInterval) -> f64 {
    if interval.median > 0.0 {
        (interval.high - interval.low) as f64 / (2.0 * interval.median)
    } else {
        0.0
    }
}

fn write_speedup(line: &mut String, speedup: &SpeedupInterval) {
    let _ = write!(
        line,
        ",\"speedup\":{:.6},\"speedup_low\":{:.6},\"speedup_high\":{:.6},\"verdict\":\"{}\"",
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
    let mut half_widths = Vec::new();
    let mut problems = Vec::new();
    for (key, cell) in &order {
        let baseline_key = CellKey {
            sorter: BASELINE.to_string(),
            workers: 1,
            ..(*key).clone()
        };
        match cell_line(key, cell, report.cells.get(&baseline_key)) {
            Ok((line, verdict, half_width)) => {
                writeln!(file, "{line}")?;
                half_widths.push(half_width);
                if let Some(verdict) = verdict {
                    let counts = verdicts
                        .entry((key.dtype.clone(), key.sorter.clone()))
                        .or_default();
                    counts[verdict as usize] += 1;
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
