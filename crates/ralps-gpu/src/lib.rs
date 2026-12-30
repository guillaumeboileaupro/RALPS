//! CUDA buffers, kernels, scans and synchronization.
//!
//! This crate must not depend on the CPU crate. The GPU backend is wgpu over Vulkan: [`choose`] and [`open`] select
//! an adapter whose shaders compute with u64, and [`check_int64`] runs such a computation (P09.2). [`probe`] checks
//! whether the CUDA compiler, the driver and an NVIDIA device are present (P09.1). [`device_bounds`] and
//! [`device_histogram`] compute the bounds and the exact histogram of a block on the GPU (P09.3).
//! [`device_exclusive_scan`] computes prefix sums, and [`device_scatter`] moves the keys of a block into the bins of
//! a partition in stable order (P09.4). [`device_sort_leaves`] sorts the leaves of a block (P09.5).
//! [`device_sort`] chains them into the sort of a block, equal to `ralps_core::reference_sort` bit for bit (P09.6).
//! [`Residency`] records where the keys of a block are current, and [`DeviceKeys`] keeps them on the device between
//! passes and transfers only the stale keys (P10.1). [`LinearCost`] and the `time_*` functions estimate the cost of a
//! transfer and of a submission (P10.2). [`DeviceMemoryPlan`] bounds the device memory of a sort before it runs, and
//! [`GpuDevice::peak_device_bytes`] measures it from the allocator of the backend (P10.3). [`choose_route`] sends a
//! block to the GPU or to the CPU, and [`hybrid_sort`] falls back to the CPU when the GPU fails (P10.4).
//! [`crossover`] gives the sizes at which the GPU is cheaper (P10.5). [`device_sort_with`] can sort a node slightly
//! above the leaf capacity in global memory instead of splitting it (P13.4).

mod adapter;
mod bounds;
mod costs;
mod global;
mod histogram;
mod leaves;
mod memory;
mod residency;
mod resident;
mod route;
mod run;
mod scan;
mod scatter;
mod sort;
mod toolchain;

pub use adapter::{
    add_one, check_int64, choose, dispatch_size, open, vulkan_adapters, AdapterKind,
    AdapterSummary, DeviceCounters, GpuDevice, GpuError, Requirement, CHECK_KEYS, CHECK_WORKGROUP,
};

pub use bounds::{device_bounds, OrderedRegions, BOUNDS_WORKGROUP};
pub use costs::{
    time_download, time_launch, time_pass_dispatch, time_upload, CostError, LaunchPipeline,
    LinearCost,
};
pub use global::{network_steps, GLOBAL_WORKGROUP};
pub use histogram::{device_histogram, FlatGrid, HISTOGRAM_WORKGROUP};
pub use leaves::{
    check_leaves, device_sort_leaves, leaf_capacity, LEAF_WORKGROUP, LEAVES_PER_DISPATCH,
};
pub use memory::{DeviceMemoryPlan, ALLOCATION_SLACK};
pub use residency::{RangeSet, Residency, ResidencyError, Side};
pub use resident::{DeviceKeys, Transfers};
pub use route::{
    choose_route, crossover, hybrid_sort, sort_routed, CpuReason, Crossover, Route, RoutePolicy,
    RoutedSort,
};
pub use run::grid_shape;
pub use scan::{device_exclusive_scan, SCAN_WORKGROUP};
pub use scatter::{device_scatter, MAX_SCATTER_BINS, SCATTER_TILE, TILES_PER_DISPATCH};
pub use sort::{
    device_sort, device_sort_with, DeviceSortOptions, DeviceSortStats, FALLBACK_DIGIT_BITS,
};
pub use toolchain::{
    parse_compiler, parse_devices, probe, CudaToolchain, Devices, Runner, SystemRunner,
    ToolchainError, ToolchainReport, Version, COMPILER, DRIVER,
};
