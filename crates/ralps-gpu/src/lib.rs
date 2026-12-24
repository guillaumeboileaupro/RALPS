//! CUDA buffers, kernels, scans and synchronization.
//!
//! This crate must not depend on the CPU crate. The GPU backend is wgpu over Vulkan: [`choose`] and [`open`] select
//! an adapter whose shaders compute with u64, and [`check_int64`] runs such a computation (P09.2). [`probe`] checks
//! whether the CUDA compiler, the driver and an NVIDIA device are present (P09.1).

mod adapter;
mod toolchain;

pub use adapter::{
    add_one, check_int64, choose, dispatch_size, open, vulkan_adapters, AdapterError, AdapterKind,
    AdapterSummary, GpuDevice, Requirement, CHECK_KEYS, CHECK_WORKGROUP,
};

pub use toolchain::{
    parse_compiler, parse_devices, probe, CudaToolchain, Devices, Runner, SystemRunner,
    ToolchainError, ToolchainReport, Version, COMPILER, DRIVER,
};
