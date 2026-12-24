//! Lists the Vulkan adapters, opens the one the sort would use and checks that its shaders compute with u64 (P09.2).
//!
//! Usage: `cargo run -p ralps-gpu --bin gpu_check [--allow-software]`
//!
//! Without `--allow-software`, only a discrete, integrated or virtual GPU is chosen. Exit status 0: the check passed,
//! and the last line says whether it is a hardware result. Exit status 2: no adapter can be used or the check failed.
//! It prints no bus address or other identifier of the machine.

use std::process::ExitCode;

use ralps_gpu::{check_int64, open, vulkan_adapters, AdapterKind, AdapterSummary, Requirement};

fn describe(summary: &AdapterSummary) -> String {
    format!(
        "{} ({:?}, {} {}), SHADER_INT64 {}, storage binding {} MiB, buffer {} MiB, workgroup storage {} KiB, \
         {} invocations per workgroup, {} workgroups per dimension",
        summary.name,
        summary.kind,
        summary.driver,
        summary.driver_info,
        summary.shader_int64,
        summary.max_storage_buffer_binding_size >> 20,
        summary.max_buffer_size >> 20,
        summary.max_compute_workgroup_storage_size >> 10,
        summary.max_compute_invocations_per_workgroup,
        summary.max_compute_workgroups_per_dimension,
    )
}

fn main() -> ExitCode {
    let requirement = match std::env::args().nth(1).as_deref() {
        None => Requirement::Hardware,
        Some("--allow-software") => Requirement::AnyAdapter,
        Some(other) => {
            eprintln!("unknown argument {other:?}; usage: gpu_check [--allow-software]");
            return ExitCode::from(2);
        }
    };
    let result = vulkan_adapters().and_then(|(_instance, adapters)| {
        for adapter in &adapters {
            println!(
                "adapter: {}",
                describe(&AdapterSummary::of_adapter(adapter))
            );
        }
        let gpu = open(&adapters, requirement)?;
        println!("chosen: {}", gpu.summary.name);
        check_int64(&gpu)?;
        Ok(gpu.summary.kind)
    });
    match result {
        Ok(kind) => {
            let class = if kind.is_hardware() {
                "hardware"
            } else {
                "software (simulated, not hardware)"
            };
            println!("u64 check: PASS on a {class} adapter");
            if kind == AdapterKind::Software {
                println!("GPU hardware checks: NOT RUN");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            println!("GPU unavailable: {error}; GPU checks NOT RUN");
            ExitCode::from(2)
        }
    }
}
