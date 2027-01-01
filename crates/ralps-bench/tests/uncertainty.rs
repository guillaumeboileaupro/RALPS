//! The uncertainty of P11.5: intervals of the median and of the speedup, and the reading of raw timings.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ralps_bench::{
    median_interval, speedup_interval, top_level_fields, RawTiming, UncertaintyError, Verdict,
};

/// C(n, k) exactly, for the binomial oracle.
fn choose(n: u128, k: u128) -> u128 {
    (0..k).fold(1, |value, index| value * (n - index) / (index + 1))
}

/// The largest rank whose order statistics cover the median with at least `level`, from exact integers.
fn exact_rank(n: u128, level: f64) -> Option<(usize, f64)> {
    let whole = 1_u128 << n;
    let mut tail = 0;
    let mut best = None;
    for rank in 1..=n / 2 {
        tail += choose(n, rank - 1);
        let coverage = 1.0 - 2.0 * tail as f64 / whole as f64;
        if coverage < level {
            break;
        }
        best = Some((rank as usize, coverage));
    }
    best
}

#[test]
fn the_median_interval_of_ten_repetitions_is_the_second_and_ninth_values() {
    let times = [90, 10, 50, 30, 70, 100, 20, 80, 40, 60];
    let interval = median_interval(&times, 0.95).unwrap();
    assert_eq!(interval.median, 55.0);
    assert_eq!((interval.low, interval.high, interval.rank), (20, 90, 2));
    assert_eq!(interval.coverage, 1.0 - 2.0 * 11.0 / 1024.0);
    // At 80 %, the third and eighth values are enough: 1 - 2 * 56 / 1024.
    let narrower = median_interval(&times, 0.8).unwrap();
    assert_eq!((narrower.low, narrower.high, narrower.rank), (30, 80, 3));
}

#[test]
fn the_rank_follows_the_exact_binomial_law() {
    for (n, level) in [
        (6, 0.95),
        (10, 0.95),
        (25, 0.95),
        (64, 0.99),
        (100, 0.95),
        (101, 0.5),
        (120, 0.95),
    ] {
        let times: Vec<u64> = (0..n).rev().collect();
        let interval = median_interval(&times, level).unwrap();
        let (rank, coverage) = exact_rank(u128::from(n), level).unwrap();
        assert_eq!(interval.rank, rank, "{n} values at {level}");
        assert!(
            (interval.coverage - coverage).abs() < 1e-12,
            "{n} values at {level}"
        );
        assert_eq!(
            (interval.low, interval.high),
            (rank as u64 - 1, n - rank as u64)
        );
    }
    // 2,000 values: 2^-2000 underflows, the logarithms do not.
    let times: Vec<u64> = (0..2000).collect();
    let interval = median_interval(&times, 0.95).unwrap();
    assert!(
        (956..=958).contains(&interval.rank),
        "rank {}",
        interval.rank
    );
    assert!(interval.coverage >= 0.95 && interval.coverage < 0.96);
}

#[test]
fn too_few_values_or_a_wrong_level_give_no_interval() {
    assert_eq!(median_interval(&[], 0.95), Err(UncertaintyError::NoValues));
    assert_eq!(
        median_interval(&[7], 0.95),
        Err(UncertaintyError::TooFewValues {
            count: 1,
            coverage: 0.0
        })
    );
    // Five values cover the median with 1 - 2/32 at most; six with 1 - 2/64.
    assert_eq!(
        median_interval(&[1, 2, 3, 4, 5], 0.95),
        Err(UncertaintyError::TooFewValues {
            count: 5,
            coverage: 0.9375
        })
    );
    let six = median_interval(&[6, 5, 4, 3, 2, 1], 0.95).unwrap();
    assert_eq!(
        (six.low, six.high, six.rank, six.coverage),
        (1, 6, 1, 0.96875)
    );
    for level in [0.0, 1.0, -0.5, 1.5, f64::NAN] {
        assert!(matches!(
            median_interval(&[1, 2, 3], level),
            Err(UncertaintyError::InvalidLevel(_))
        ));
    }
    // Equal times give an interval of width zero.
    let equal = median_interval(&[5; 10], 0.95).unwrap();
    assert_eq!((equal.median, equal.low, equal.high), (5.0, 5, 5));
}

#[test]
fn the_speedup_interval_separates_faster_slower_and_undecided() {
    let baseline = [100, 104, 98, 101, 99, 103, 97, 102, 100, 96];
    let faster = [50, 52, 49, 51, 48, 50, 53, 47, 50, 51];
    let interval = speedup_interval(&baseline, &faster, 0.95, 2000, 1).unwrap();
    assert!((interval.speedup - 2.0).abs() < 0.02, "{interval:?}");
    assert!(interval.low <= interval.speedup && interval.speedup <= interval.high);
    assert!(interval.low > 1.8 && interval.high < 2.2, "{interval:?}");
    assert_eq!(interval.verdict(), Verdict::Faster);
    assert_eq!(
        speedup_interval(&faster, &baseline, 0.95, 2000, 1)
            .unwrap()
            .verdict(),
        Verdict::Slower
    );
    // Times that overlap cannot be told apart.
    let noisy = [80, 130, 95, 110, 70, 120, 100, 90, 105, 125];
    let undecided = speedup_interval(&baseline, &noisy, 0.95, 2000, 1).unwrap();
    assert_eq!(undecided.verdict(), Verdict::Undecided, "{undecided:?}");
    assert!(undecided.low < 1.0 && undecided.high > 1.0);
    // Constant samples: every resample gives the same ratio.
    let constant = speedup_interval(&[30; 4], &[20; 7], 0.95, 100, 9).unwrap();
    assert_eq!(
        (constant.speedup, constant.low, constant.high),
        (1.5, 1.5, 1.5)
    );
    // The median of an even sample is the mean of its two middle values.
    assert_eq!(
        speedup_interval(&[20, 10], &[10], 0.95, 10, 1)
            .unwrap()
            .speedup,
        1.5
    );
    // A wider level gives a wider interval.
    let wide = speedup_interval(&baseline, &noisy, 0.99, 2000, 1).unwrap();
    assert!(wide.low <= undecided.low && wide.high >= undecided.high);
}

#[test]
fn the_bootstrap_percentiles_are_those_of_the_resampled_ratios() {
    // The median of two draws of [1, 2] is 1, 1.5 or 2 with probabilities 1/4, 1/2 and 1/4, so the ratios are
    // 10, 20/3 and 5. At 60 %, the 20 % and 80 % quantiles are 5 and 10.
    let interval = speedup_interval(&[10], &[1, 2], 0.6, 10_000, 3).unwrap();
    assert_eq!(
        (interval.speedup, interval.low, interval.high),
        (10.0 / 1.5, 5.0, 10.0)
    );
    // With two resamples the quantiles lie between them, so they are not always one of the ratios.
    let ratios = [5.0, 20.0 / 3.0, 10.0];
    let between = (0..20).any(|seed| {
        let interval = speedup_interval(&[10], &[1, 2], 0.5, 2, seed).unwrap();
        !ratios.contains(&interval.low) || !ratios.contains(&interval.high)
    });
    assert!(between);
    // Every value can be drawn: two draws of 100 among four make a median above 50.
    let outlier = speedup_interval(&[10], &[1, 1, 1, 100], 0.95, 1000, 5).unwrap();
    assert!(outlier.low < 0.2 && outlier.high == 10.0, "{outlier:?}");
    // Equal medians: the interval is 1, which is not faster.
    let equal = speedup_interval(&[7; 3], &[7; 5], 0.95, 100, 1).unwrap();
    assert_eq!(
        (equal.low, equal.high, equal.verdict()),
        (1.0, 1.0, Verdict::Undecided)
    );
}

#[test]
fn the_bootstrap_depends_only_on_its_seed() {
    let baseline = [100, 140, 98, 120, 99, 103, 97, 132, 100, 96];
    let times = [90, 95, 70, 101, 88, 120, 93, 85, 99, 80];
    let first = speedup_interval(&baseline, &times, 0.95, 500, 42).unwrap();
    assert_eq!(
        first,
        speedup_interval(&baseline, &times, 0.95, 500, 42).unwrap()
    );
    let other = speedup_interval(&baseline, &times, 0.95, 500, 43).unwrap();
    assert_eq!(first.speedup, other.speedup);
    assert_ne!((first.low, first.high), (other.low, other.high));
}

#[test]
fn a_speedup_without_values_or_with_a_zero_time_is_refused() {
    let times = [1, 2, 3];
    assert_eq!(
        speedup_interval(&[], &times, 0.95, 10, 1),
        Err(UncertaintyError::NoValues)
    );
    assert_eq!(
        speedup_interval(&times, &[], 0.95, 10, 1),
        Err(UncertaintyError::NoValues)
    );
    assert_eq!(
        speedup_interval(&times, &[4, 0], 0.95, 10, 1),
        Err(UncertaintyError::ZeroTime)
    );
    assert_eq!(
        speedup_interval(&times, &times, 0.95, 0, 1),
        Err(UncertaintyError::NoResamples)
    );
    assert!(matches!(
        speedup_interval(&times, &times, 1.0, 10, 1),
        Err(UncertaintyError::InvalidLevel(_))
    ));
    // A baseline of zero is a speedup of zero, not an error.
    let zero = speedup_interval(&[0, 0], &times, 0.95, 10, 1).unwrap();
    assert_eq!((zero.speedup, zero.low, zero.high), (0.0, 0.0, 0.0));
}

fn timing(sorter: &str, repetition: usize, elapsed_ns: u64) -> String {
    RawTiming {
        input: "uniform",
        dtype: "u64",
        n: 1000,
        seed: 42,
        sha256: "ab12",
        sorter,
        workers: 1,
        repetition,
        elapsed_ns,
        peak_bytes: None,
        valid: true,
    }
    .json()
}

#[test]
fn a_raw_timing_line_is_read_again() {
    let timing = RawTiming {
        input: "zipf",
        dtype: "f64",
        n: 1_000_000,
        seed: u64::MAX,
        sha256: "7494d2",
        sorter: "parallel-12",
        workers: 12,
        repetition: 9,
        elapsed_ns: 14_400_000,
        peak_bytes: Some(86_724_608),
        valid: false,
    };
    assert_eq!(RawTiming::parse(&timing.json()), Some(timing.clone()));
    let without_peak = RawTiming {
        peak_bytes: None,
        ..timing.clone()
    };
    assert_eq!(RawTiming::parse(&without_peak.json()), Some(without_peak));
    // Spaces between the tokens are allowed.
    let spaced = timing.json().replace(',', " , ").replace(':', " : ");
    assert_eq!(
        RawTiming::parse(&format!("  {spaced} ")),
        Some(timing.clone())
    );
    let line = timing.json();
    let broken = [
        line.replace("\"valid\":false", "\"valid\":\"no\""),
        line.replace("\"peak_bytes\":86724608", "\"peak_bytes\":\"86724608\""),
        line.replace("\"elapsed_ns\":14400000", "\"elapsed_ns\":-1"),
        line.replace("\"workers\":12", "\"workers\":1.5"),
        line.replace("\"zipf\"", "\"zi\\\"pf\""),
        line.replace("\"zipf\"", "zipf"),
        line.replace(",\"seed\":18446744073709551615", ""),
        line.replace("\"n\":1000000", "\"n\":1000000,\"n\":5"),
        line.replace('}', "}x"),
        format!("{line}{line}"),
        line.trim_end_matches('}').to_string(),
        String::new(),
    ];
    for line in &broken {
        assert_eq!(RawTiming::parse(line), None, "{line}");
    }
}

#[test]
fn top_level_fields_keep_nested_values_whole() {
    let fields = top_level_fields(r#"{"a":{"b":[1,{"c":"}"}]},"d":"x,y","e" : null}"#).unwrap();
    assert_eq!(
        fields,
        [
            ("a", r#"{"b":[1,{"c":"}"}]}"#),
            ("d", "\"x,y\""),
            ("e", "null")
        ]
    );
    assert_eq!(top_level_fields("{}"), Some(vec![]));
    assert_eq!(
        top_level_fields(r#"{"a":"\"}"}"#),
        Some(vec![("a", r#""\"}""#)])
    );
    for broken in [
        r#"{"a":"open}"#,
        r#"{"a"}"#,
        r#"{"a":1,}"#,
        r#"{,}"#,
        "[1]",
        r#"{"a":1}}"#,
        "{",
    ] {
        assert_eq!(top_level_fields(broken), None, "{broken}");
    }
}

fn scratch(name: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("ralps-uncertainty-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

/// The environment line of `raw_timings`, which declares the number of repetitions.
const HEADER: &str = r#"{"commit":"abc123","compiler":"rustc","repetitions":"10"}"#;

/// Run the program on `header` and `lines`.
fn run_with_header(name: &str, header: &str, lines: &[String]) -> (bool, String, String) {
    let directory = scratch(name);
    let raw = directory.join("raw.jsonl");
    let output = directory.join("out.jsonl");
    let mut text = format!("{header}\n");
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    fs::write(&raw, text).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_uncertainty"))
        .arg(&raw)
        .arg(&output)
        .output()
        .unwrap();
    let written = fs::read_to_string(&output).unwrap_or_default();
    let _ = fs::remove_dir_all(&directory);
    (
        result.status.success(),
        String::from_utf8_lossy(&result.stdout).into_owned(),
        written,
    )
}

/// Run the program on `lines` after [`HEADER`] and return its status, standard output and output file.
fn run_program(name: &str, lines: &[String]) -> (bool, String, String) {
    run_with_header(name, HEADER, lines)
}

fn cell(sorter: &str, times: impl IntoIterator<Item = u64>) -> Vec<String> {
    times
        .into_iter()
        .enumerate()
        .map(|(repetition, time)| timing(sorter, repetition, time))
        .collect()
}

#[test]
fn the_program_writes_one_line_per_cell() {
    let mut lines = cell("std", [100, 104, 98, 101, 99, 103, 97, 102, 100, 96]);
    // Spaces around a colon are valid JSON: these lines are still repetitions.
    let spaced = cell("parallel-2", [50, 52, 49, 51, 48, 50, 53, 47, 50, 51]);
    lines.extend(
        spaced
            .iter()
            .map(|line| line.replace("\"repetition\":", "\"repetition\" : ")),
    );
    let (success, stdout, written) = run_program("nominal", &lines);
    assert!(success, "{stdout}");
    assert!(
        stdout.contains("2 cells") && stdout.contains("0 problems"),
        "{stdout}"
    );
    let written: Vec<&str> = written.lines().collect();
    assert_eq!(written.len(), 3);
    assert!(
        written[0].contains("\"source_commit\":\"abc123\""),
        "{}",
        written[0]
    );
    assert!(written[1].contains("\"sorter\":\"std\"") && !written[1].contains("speedup"));
    assert!(
        written[1].contains("\"median_ns\":100,") && written[1].contains("\"median_low_ns\":97,")
    );
    assert!(
        written[2].contains("\"verdict\":\"faster\""),
        "{}",
        written[2]
    );
    // The program never replaces a result.
    let directory = scratch("exists");
    let raw = directory.join("raw.jsonl");
    fs::write(&raw, lines.join("\n")).unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_uncertainty"))
        .arg(&raw)
        .arg(&raw)
        .status()
        .unwrap();
    assert!(!status.success());
    let _ = fs::remove_dir_all(&directory);
}

#[test]
fn the_program_compares_each_parallel_recursion_with_rayon_of_as_many_workers() {
    let std_times = [100, 104, 98, 101, 99, 103, 97, 102, 100, 96];
    let mut lines = cell("std", std_times);
    lines.extend(cell("parallel-2", [50, 52, 49, 51, 48, 50, 53, 47, 50, 51]));
    lines.extend(cell("rayon-2", [70, 72, 69, 71, 68, 70, 73, 67, 70, 71]));
    // A recursion without a Rayon of its size gets no comparison.
    lines.extend(cell(
        "parallel-4",
        [200, 202, 199, 201, 198, 200, 203, 197, 200, 201],
    ));
    let (success, stdout, written) = run_program("rayon", &lines);
    assert!(success, "{stdout}");
    let line = |sorter: &str| {
        let name = format!("\"sorter\":\"{sorter}\"");
        written
            .lines()
            .find(|line| line.contains(&name))
            .unwrap()
            .to_string()
    };
    let parallel = line("parallel-2");
    assert!(parallel.contains("\"verdict\":\"faster\""), "{parallel}");
    assert!(parallel.contains("\"rayon_speedup\":1.4"), "{parallel}");
    assert!(
        parallel.contains("\"rayon_verdict\":\"faster\""),
        "{parallel}"
    );
    assert!(
        parallel.contains("\"rayon_speedup_low\":") && parallel.contains("\"rayon_speedup_high\":")
    );
    let rayon = line("rayon-2");
    assert!(
        rayon.contains("\"verdict\":\"faster\"") && !rayon.contains("rayon_"),
        "{rayon}"
    );
    let slower = line("parallel-4");
    assert!(
        slower.contains("\"verdict\":\"slower\"") && !slower.contains("rayon_"),
        "{slower}"
    );
    assert!(!line("std").contains("speedup"));
    assert!(
        stdout.contains("speedup over Rayon with as many workers"),
        "{stdout}"
    );
    assert!(
        stdout
            .split("speedup over Rayon")
            .nth(1)
            .is_some_and(|section| section.contains("u64 parallel-2    1 /  0 /  0")),
        "{stdout}"
    );
    // Without Rayon, the output has no comparison and the summary no section.
    let (success, stdout, written) = run_program("no-rayon", &lines[..20]);
    assert!(
        success && !written.contains("rayon_") && !stdout.contains("Rayon"),
        "{stdout}"
    );
    // An input that lacks the Rayon of another input is a problem.
    let mut missing = lines.clone();
    missing.extend(
        cell("std", std_times)
            .iter()
            .chain(&cell("parallel-2", std_times))
            .chain(&cell("parallel-4", std_times))
            .map(|line| line.replace("\"uniform\"", "\"zipf\"")),
    );
    let (success, stdout, _) = run_program("missing-rayon", &missing);
    assert!(
        !success && stdout.contains("u64 zipf: no rayon-2 with 1 workers"),
        "{stdout}"
    );
}

#[test]
fn the_program_fails_on_a_broken_raw_file() {
    let std_times = [100, 104, 98, 101, 99, 103, 97, 102, 100, 96];
    let mut missing = cell("std", std_times);
    missing.remove(4);
    // Losing the last repetition leaves 0 to 8, which only the declared count reveals.
    let mut truncated = cell("std", std_times);
    truncated.pop();
    let mut other_input = cell("std", std_times);
    other_input.extend(cell("parallel-2", std_times));
    other_input.extend(
        cell("std", std_times)
            .iter()
            .map(|line| line.replace("\"uniform\"", "\"zipf\"")),
    );
    let mut repeated = cell("std", std_times);
    repeated.push(timing("std", 3, 100));
    let mut invalid = cell("std", std_times);
    invalid[2] = invalid[2].replace("\"valid\":true", "\"valid\":false");
    let mut unreadable = cell("std", std_times);
    unreadable[0] = unreadable[0].replace("\"elapsed_ns\":100", "\"elapsed_ns\":\"100\"");
    let cases = [
        (
            "missing",
            missing,
            "std: 9 repetitions, not 0 to 10 - 1 once each",
        ),
        (
            "truncated",
            truncated,
            "std: 9 repetitions, not 0 to 10 - 1 once each",
        ),
        (
            "repeated",
            repeated,
            "std: 11 repetitions, not 0 to 10 - 1 once each",
        ),
        (
            "missing-sorter",
            other_input,
            "u64 zipf: no parallel-2 with 1 workers",
        ),
        (
            "not-json",
            vec!["garbage".to_string()],
            "line 2: not a JSON object",
        ),
        ("invalid", invalid, "invalid output"),
        ("unreadable", unreadable, "not a raw timing"),
        (
            "no-baseline",
            cell("parallel-2", std_times),
            "no std baseline",
        ),
        ("empty", Vec::new(), "no repetition in the raw file"),
    ];
    for (name, lines, problem) in cases {
        let (success, stdout, _) = run_program(name, &lines);
        assert!(!success, "{name}: {stdout}");
        assert!(stdout.contains(problem), "{name}: {stdout}");
    }
    let five = r#"{"commit":"abc123","repetitions":"5"}"#;
    let (success, stdout, _) = run_with_header("too-few", five, &cell("std", [1, 2, 3, 4, 5]));
    assert!(
        !success && stdout.contains("cover the median with only 0.9375"),
        "{stdout}"
    );
    let (success, stdout, _) = run_with_header(
        "undeclared",
        "{\"commit\":\"abc123\"}",
        &cell("std", std_times),
    );
    assert!(
        !success && stdout.contains("no declared number of repetitions"),
        "{stdout}"
    );
}

#[test]
fn the_program_compares_each_samplesort_with_rayon_of_as_many_workers() {
    let mut lines = cell("std", [100, 104, 98, 101, 99, 103, 97, 102, 100, 96]);
    lines.extend(cell("rayon-2", [70, 72, 69, 71, 68, 70, 73, 67, 70, 71]));
    lines.extend(cell(
        "samplesort-2",
        [35, 36, 34, 35, 36, 35, 34, 36, 35, 35],
    ));
    // A samplesort without a Rayon of its size gets no comparison.
    lines.extend(cell(
        "samplesort-4",
        [90, 91, 89, 90, 92, 90, 88, 91, 90, 89],
    ));
    let (success, stdout, written) = run_program("samplesort", &lines);
    assert!(success, "{stdout}");
    let line = |sorter: &str| {
        let name = format!("\"sorter\":\"{sorter}\"");
        written
            .lines()
            .find(|line| line.contains(&name))
            .unwrap()
            .to_string()
    };
    let sample = line("samplesort-2");
    assert!(sample.contains("\"rayon_speedup\":2.0"), "{sample}");
    assert!(sample.contains("\"rayon_verdict\":\"faster\""), "{sample}");
    let alone = line("samplesort-4");
    assert!(
        alone.contains("\"verdict\":\"faster\"") && !alone.contains("rayon_"),
        "{alone}"
    );
    assert!(
        stdout
            .split("speedup over Rayon")
            .nth(1)
            .is_some_and(|section| section.contains("u64 samplesort-2  1 /  0 /  0")),
        "{stdout}"
    );
}
