//! CUDA buffers, kernels, scans and synchronization.
//!
//! This crate must not depend on the CPU crate. It has no device code and no CUDA dependency yet. [`probe`] checks
//! whether the CUDA compiler, the driver and a device are present (P09.1).

mod toolchain;

pub use toolchain::{
    parse_compiler, parse_devices, probe, CudaToolchain, Devices, Runner, SystemRunner,
    ToolchainError, ToolchainReport, Version, COMPILER, DRIVER,
};
