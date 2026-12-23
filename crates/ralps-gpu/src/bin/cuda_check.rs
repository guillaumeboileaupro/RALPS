//! Prints whether the CUDA compiler, the driver and a device are present (P09.1).
//!
//! Usage: `cargo run -p ralps-gpu --bin cuda_check`
//!
//! Exit status 0: the toolchain can be used. Exit status 2: a part is missing or failed, and the GPU checks are
//! NOT RUN.
//! It prints versions only, no device name or identifier.

use std::process::ExitCode;

use ralps_gpu::{probe, SystemRunner, COMPILER, DRIVER};

fn main() -> ExitCode {
    let report = probe(&SystemRunner);
    match &report.compiler {
        Ok(version) => println!("{COMPILER}: CUDA {version}"),
        Err(error) => println!("{COMPILER}: unavailable: {error}"),
    }
    match &report.devices {
        Ok(devices) => {
            let capabilities: Vec<String> = devices
                .compute_capabilities
                .iter()
                .map(ToString::to_string)
                .collect();
            println!(
                "{DRIVER}: driver {}, compute capabilities {}",
                devices.driver,
                capabilities.join(" ")
            );
        }
        Err(error) => println!("{DRIVER}: unavailable: {error}"),
    }
    match report.into_toolchain() {
        Ok(_) => {
            println!("CUDA toolchain: usable");
            ExitCode::SUCCESS
        }
        Err(error) => {
            println!("CUDA toolchain: unavailable ({error}); GPU checks NOT RUN");
            ExitCode::from(2)
        }
    }
}
