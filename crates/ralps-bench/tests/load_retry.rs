//! Checks `--max-other-load` of P14.3: the limit is parsed at the front of the arguments and refused outside 0 to
//! 100, a load above it is detected and an unknown load never is, a failed measurement is never retried, and
//! `scaling_matrix` under a limit ends every input measured, not run or disturbed.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[path = "../src/bin/common/mod.rs"]
mod bench_common;

use bench_common::{load_decision, max_other_load, over_load, LoadDecision, LOAD_ATTEMPTS};

fn arguments(values: &[&str]) -> std::iter::Peekable<std::vec::IntoIter<String>> {
    values
        .iter()
        .map(|value| (*value).to_string())
        .collect::<Vec<_>>()
        .into_iter()
        .peekable()
}

#[test]
fn the_limit_is_read_at_the_front_and_leaves_the_other_arguments() {
    let mut given = arguments(&["--max-other-load", "20", "--rayon", "out"]);
    assert_eq!(max_other_load(&mut given), Ok(Some(20.0)));
    assert_eq!(given.next().as_deref(), Some("--rayon"));
    let mut without = arguments(&["--rayon", "--max-other-load", "20"]);
    assert_eq!(max_other_load(&mut without), Ok(None));
    assert_eq!(without.next().as_deref(), Some("--rayon"));
    assert_eq!(
        max_other_load(&mut arguments(&["--max-other-load", "0"])),
        Ok(Some(0.0))
    );
    for wrong in [
        &["--max-other-load"][..],
        &["--max-other-load", "100"],
        &["--max-other-load", "-1"],
    ] {
        assert!(max_other_load(&mut arguments(wrong)).is_err(), "{wrong:?}");
    }
    assert!(max_other_load(&mut arguments(&["--max-other-load", "NaN"])).is_err());
    assert!(max_other_load(&mut arguments(&["--max-other-load", "x"])).is_err());
    assert_eq!(LOAD_ATTEMPTS, 10);
}

#[test]
fn only_a_known_load_above_the_limit_is_over() {
    assert!(over_load("20.1", Some(20.0)));
    assert!(!over_load("20.0", Some(20.0)));
    assert!(!over_load("3.5", Some(20.0)));
    assert!(!over_load("null", Some(20.0)));
    assert!(!over_load("95.0", None));
}

#[test]
fn a_failed_measurement_is_kept_whatever_the_load() {
    let limit = Some(20.0);
    // A noisy but valid attempt is measured again, then the input is disturbed at the last attempt.
    assert_eq!(load_decision(true, 1, "35.0", limit), LoadDecision::Retry);
    assert_eq!(
        load_decision(true, LOAD_ATTEMPTS - 1, "35.0", limit),
        LoadDecision::Retry
    );
    assert_eq!(
        load_decision(true, LOAD_ATTEMPTS, "35.0", limit),
        LoadDecision::Disturbed
    );
    assert_eq!(load_decision(true, 3, "12.0", limit), LoadDecision::Keep);
    // A failed attempt is kept, so that its error is reported and not hidden by a later attempt.
    for attempt in [1, LOAD_ATTEMPTS] {
        assert_eq!(
            load_decision(false, attempt, "35.0", limit),
            LoadDecision::Keep
        );
        assert_eq!(
            load_decision(false, attempt, "12.0", limit),
            LoadDecision::Keep
        );
    }
    assert_eq!(load_decision(true, 1, "95.0", None), LoadDecision::Keep);
}

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("ralps-load-retry-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn scaling_matrix_refuses_a_wrong_limit_and_ends_every_input_under_a_limit() {
    let directory = scratch("scaling");
    let wrong = Command::new(env!("CARGO_BIN_EXE_scaling_matrix"))
        .args(["--max-other-load", "150"])
        .arg(directory.join("wrong.jsonl"))
        .arg("1000")
        .output()
        .unwrap();
    assert!(!wrong.status.success());
    assert!(!directory.join("wrong.jsonl").exists());
    let output = directory.join("out.jsonl");
    let run = Command::new(env!("CARGO_BIN_EXE_scaling_matrix"))
        .args(["--max-other-load", "99.9", "--samplesort"])
        .arg(&output)
        .arg("1000")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "{stderr}");
    let written = fs::read_to_string(&output).unwrap();
    // The load is counted in ticks of 10 ms, so an input of a few milliseconds can read 100 %: an attempt may be
    // discarded even under this limit, and the test does not depend on it. Each input still ends measured or not run,
    // and a discarded attempt is never the last of 10.
    let kept = |line: &&str| {
        (line.contains("\"other_programs_percent\"")
            && !line.contains("discarded_attempt")
            && !line.contains("\"disturbed\""))
            || line.contains("\"not_run\"")
    };
    let inputs = written.lines().filter(kept).count();
    let disturbed = written
        .lines()
        .filter(|line| line.contains("\"disturbed\""))
        .count();
    assert_eq!(inputs + disturbed, 13, "{written}");
    for line in written
        .lines()
        .filter(|line| line.contains("discarded_attempt"))
    {
        assert!(line.contains("\"other_programs_percent\":"), "{line}");
    }
    let _ = fs::remove_dir_all(&directory);
}
