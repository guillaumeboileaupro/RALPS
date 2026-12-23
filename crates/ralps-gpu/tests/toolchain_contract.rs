//! Checks the detection of the CUDA toolchain (P09.1) with recorded outputs, and the runner with real processes.
//! No test needs CUDA.

use std::collections::HashMap;

use ralps_gpu::{
    parse_compiler, parse_devices, probe, Devices, Runner, SystemRunner, ToolchainError, Version,
    COMPILER, DRIVER,
};

const NVCC: &str = "nvcc: NVIDIA (R) Cuda compiler driver\n\
Copyright (c) 2005-2024 NVIDIA Corporation\n\
Built on Thu_Mar_28_02:18:24_PDT_2024\n\
Cuda compilation tools, release 12.4, V12.4.131\n\
Build cuda_12.4.r12.4/compiler.34097967_0\n";

/// Answers each program with a recorded result; a program without an answer is missing.
struct Recorded(HashMap<&'static str, Result<String, ToolchainError>>);

impl Recorded {
    fn new(answers: [(&'static str, Result<&str, ToolchainError>); 2]) -> Self {
        let answers = answers
            .into_iter()
            .map(|(program, answer)| (program, answer.map(str::to_string)));
        Self(answers.collect())
    }
}

impl Runner for Recorded {
    fn run(&self, program: &'static str, _: &[&str]) -> Result<String, ToolchainError> {
        let missing = Err(ToolchainError::Missing { program });
        self.0.get(program).cloned().unwrap_or(missing)
    }
}

fn version(major: u32, minor: u32) -> Version {
    Version { major, minor }
}

#[test]
fn a_complete_toolchain_is_usable() {
    let runner = Recorded::new([
        (COMPILER, Ok(NVCC)),
        (DRIVER, Ok("550.54.14, 8.6\n550.54.14, 7.5\n")),
    ]);
    let toolchain = probe(&runner).into_toolchain().unwrap();
    assert_eq!(toolchain.compiler, version(12, 4));
    let devices = Devices {
        driver: "550.54.14".to_string(),
        compute_capabilities: vec![version(8, 6), version(7, 5)],
    };
    assert_eq!(toolchain.devices, devices);
}

#[test]
fn every_missing_part_is_reported() {
    let report = probe(&Recorded(HashMap::new()));
    assert_eq!(
        report.compiler,
        Err(ToolchainError::Missing { program: COMPILER })
    );
    assert_eq!(
        report.devices,
        Err(ToolchainError::Missing { program: DRIVER })
    );
    // The compiler is reported first.
    let error = report.into_toolchain().unwrap_err();
    assert_eq!(error, ToolchainError::Missing { program: COMPILER });

    // A compiler without a driver, as on a machine without an NVIDIA device.
    let failed = ToolchainError::Failed {
        program: DRIVER,
        status: Some(9),
        message: "NVIDIA-SMI has failed because it couldn't communicate with the NVIDIA driver."
            .to_string(),
    };
    let runner = Recorded::new([(COMPILER, Ok(NVCC)), (DRIVER, Err(failed.clone()))]);
    let report = probe(&runner);
    assert_eq!(report.compiler, Ok(version(12, 4)));
    assert_eq!(report.into_toolchain(), Err(failed));

    // A driver that lists no device.
    let runner = Recorded::new([(COMPILER, Ok(NVCC)), (DRIVER, Ok("\n"))]);
    assert_eq!(
        probe(&runner).into_toolchain(),
        Err(ToolchainError::NoDevice)
    );
}

#[test]
fn unexpected_compiler_outputs_are_rejected() {
    let line = |release: &str| format!("Cuda compilation tools, release {release}, V0\n");
    for release in [
        "12",
        "12.",
        ".4",
        "twelve.4",
        "12.4.1",
        "-1.4",
        "+1.4",
        "99999999999.4",
        " 12.x",
    ] {
        assert_eq!(parse_compiler(&line(release)), None, "{release:?}");
    }
    assert_eq!(parse_compiler(""), None);
    assert_eq!(
        parse_compiler(&format!("{}{}", line("12.4"), line("11.8"))),
        None
    );
    assert_eq!(parse_compiler(&line("11.8")), Some(version(11, 8)));

    let runner = Recorded::new([(COMPILER, Ok("nvcc 12.4")), (DRIVER, Ok("550.54.14, 8.6"))]);
    let report = probe(&runner);
    assert!(matches!(
        report.compiler,
        Err(ToolchainError::Unparsable {
            program: COMPILER,
            ..
        })
    ));
    assert!(report.devices.is_ok());
}

#[test]
fn unexpected_driver_outputs_are_rejected() {
    for output in [
        "550.54.14",
        "550.54.14, [N/A]",
        ", 8.6",
        "550..14, 8.6",
        "550.54.14, 8",
        "550.54.14, 8.6\n535.104.05, 8.6",
        "No devices were found",
    ] {
        let error = parse_devices(output).unwrap_err();
        assert!(
            matches!(
                error,
                ToolchainError::Unparsable {
                    program: DRIVER,
                    ..
                }
            ),
            "{output:?}"
        );
    }
    assert_eq!(parse_devices(""), Err(ToolchainError::NoDevice));
    let devices = parse_devices("  535.104.05 ,  9.0 \r\n").unwrap();
    assert_eq!(devices.driver, "535.104.05");
    assert_eq!(devices.compute_capabilities, vec![version(9, 0)]);
}

#[test]
fn the_system_runner_reports_missing_and_failed_programs() {
    // A name that no system has, in place of nvcc.
    struct Absent;
    impl Runner for Absent {
        fn run(&self, _: &'static str, args: &[&str]) -> Result<String, ToolchainError> {
            SystemRunner.run("ralps-no-such-program-p09", args)
        }
    }
    let report = probe(&Absent);
    let missing = ToolchainError::Missing {
        program: "ralps-no-such-program-p09",
    };
    assert_eq!(report.compiler, Err(missing.clone()));
    assert_eq!(report.devices, Err(missing));

    if cfg!(unix) {
        let failed = SystemRunner
            .run("sh", &["-c", "echo broken >&2; exit 3"])
            .unwrap_err();
        let expected = ToolchainError::Failed {
            program: "sh",
            status: Some(3),
            message: "broken".to_string(),
        };
        assert_eq!(failed, expected);
        assert_eq!(
            SystemRunner.run("sh", &["-c", "echo 12.4"]),
            Ok("12.4\n".to_string())
        );
    }
}
