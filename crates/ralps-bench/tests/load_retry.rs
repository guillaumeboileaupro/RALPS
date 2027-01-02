//! Checks `--max-other-load` of P14.3: the limit is parsed at the front of the arguments and refused outside 0 to
//! 100, a load above it is detected and an unknown load never is, and a limit that other programs cannot reach
//! leaves the output of `scaling_matrix` without a discarded or disturbed input.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[path = "../src/bin/common/mod.rs"]
mod bench_common;

use bench_common::{max_other_load, over_load, LOAD_ATTEMPTS};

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

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("ralps-load-retry-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn scaling_matrix_refuses_a_wrong_limit_and_keeps_every_input_below_a_high_one() {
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
    assert!(
        !written.contains("discarded_attempt") && !written.contains("disturbed"),
        "{stderr}"
    );
    // Each input is measured or recorded as not run, as without the flag.
    let inputs = written
        .lines()
        .filter(|line| line.contains("\"other_programs_percent\"") || line.contains("\"not_run\""))
        .count();
    assert_eq!(inputs, 13, "{written}");
    let _ = fs::remove_dir_all(&directory);
}
