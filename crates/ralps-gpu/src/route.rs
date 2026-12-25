//! Routing of a block between the GPU and the CPU, and fallback to the CPU (P10.4).
//!
//! [`choose_route`] decides before anything runs, from the adapter, the device memory plan of P10.3 and the costs of
//! P10.2: the GPU only when there is a device, the plan fits in its limits and in the bytes available, and its
//! estimate is strictly lower than the estimate of the CPU. [`sort_routed`] then runs the chosen sort. A GPU sort
//! that fails leaves the keys unchanged, as `device_sort` promises, and the CPU sorts them instead. This crate does
//! not depend on the CPU crate, so the CPU sort is given by the caller.

use std::mem::size_of;

use ralps_core::{SortConfig, SortKey};

use crate::{
    device_sort, AdapterSummary, DeviceMemoryPlan, DeviceSortStats, GpuDevice, GpuError, LinearCost,
};

/// What the router knows of the two backends. The costs are of the whole sort of a block, as a function of its
/// bytes; on the development laptop, [`crate::time_upload`] and `gpu_costs` measure them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoutePolicy {
    /// Estimated time of `device_sort`, including its transfers.
    pub gpu: LinearCost,
    /// Estimated time of the CPU sort.
    pub cpu: LinearCost,
    /// Bytes the device may allocate for the sort. On an integrated GPU this is main memory.
    pub available_device_bytes: u64,
}

/// Why a block is sorted on the CPU.
#[derive(Debug, Clone, PartialEq)]
pub enum CpuReason {
    /// No GPU device was given.
    NoDevice,
    /// A buffer of the sort does not fit in the limits of the adapter: the error of [`DeviceMemoryPlan::new`].
    TooLarge(GpuError),
    /// The device memory of the sort exceeds the bytes available: the error of [`DeviceMemoryPlan::check`].
    OutOfMemory(GpuError),
    /// The GPU estimate is not lower than the CPU estimate, or one of them is not a number.
    Cheaper { gpu_ns: f64, cpu_ns: f64 },
    /// The GPU was chosen and failed; the CPU sorted the unchanged keys.
    GpuFailed(GpuError),
}

/// Where a block is sorted.
#[derive(Debug, Clone, PartialEq)]
pub enum Route {
    /// On the GPU, whose estimate is lower.
    Gpu { gpu_ns: f64, cpu_ns: f64 },
    /// On the CPU.
    Cpu(CpuReason),
}

/// The route a sort took, and the statistics of the GPU sort when it succeeded.
#[derive(Debug, Clone, PartialEq)]
pub struct RoutedSort {
    pub route: Route,
    pub gpu: Option<DeviceSortStats>,
}

/// Decide where to sort `keys` keys of `key_bytes` bytes each with the grids of `config`.
///
/// The checks come in this order: a device, the plan of its device memory, the bytes available, then the costs.
pub fn choose_route(
    keys: usize,
    key_bytes: usize,
    config: &SortConfig,
    adapter: Option<&AdapterSummary>,
    policy: &RoutePolicy,
) -> Route {
    let Some(adapter) = adapter else {
        return Route::Cpu(CpuReason::NoDevice);
    };
    let plan = match DeviceMemoryPlan::new(keys, config, adapter) {
        Ok(plan) => plan,
        Err(error) => return Route::Cpu(CpuReason::TooLarge(error)),
    };
    if let Err(error) = plan.check(policy.available_device_bytes) {
        return Route::Cpu(CpuReason::OutOfMemory(error));
    }
    let bytes = keys as f64 * key_bytes as f64;
    let gpu_ns = policy.gpu.estimate_bytes(bytes);
    let cpu_ns = policy.cpu.estimate_bytes(bytes);
    // A comparison with NaN is false, so an estimate that is not a number keeps the block on the CPU.
    if gpu_ns < cpu_ns {
        Route::Gpu { gpu_ns, cpu_ns }
    } else {
        Route::Cpu(CpuReason::Cheaper { gpu_ns, cpu_ns })
    }
}

/// Sort `keys` along `route`: with `gpu_sort` for [`Route::Gpu`], with `cpu_sort` otherwise or when `gpu_sort`
/// fails.
///
/// `gpu_sort` must leave the keys unchanged when it fails, as `device_sort` does; the CPU then sorts them and the
/// route becomes [`CpuReason::GpuFailed`].
pub fn sort_routed<K: SortKey>(
    keys: &mut [K],
    route: Route,
    gpu_sort: impl FnOnce(&mut [K]) -> Result<DeviceSortStats, GpuError>,
    cpu_sort: impl FnOnce(&mut [K]),
) -> RoutedSort {
    if let Route::Gpu { .. } = route {
        match gpu_sort(keys) {
            Ok(stats) => {
                return RoutedSort {
                    route,
                    gpu: Some(stats),
                }
            }
            Err(error) => {
                cpu_sort(keys);
                return RoutedSort {
                    route: Route::Cpu(CpuReason::GpuFailed(error)),
                    gpu: None,
                };
            }
        }
    }
    cpu_sort(keys);
    RoutedSort { route, gpu: None }
}

/// Route `keys` with [`choose_route`] and sort them with `device_sort` on `gpu` or with `cpu_sort`.
pub fn hybrid_sort<K: SortKey>(
    gpu: Option<&GpuDevice>,
    keys: &mut [K],
    config: &SortConfig,
    policy: &RoutePolicy,
    cpu_sort: impl FnOnce(&mut [K]),
) -> RoutedSort {
    let route = choose_route(
        keys.len(),
        size_of::<K>(),
        config,
        gpu.map(|gpu| &gpu.summary),
        policy,
    );
    let gpu_sort = |keys: &mut [K]| match gpu {
        Some(gpu) => device_sort(gpu, keys, config),
        None => Err(GpuError::NoAdapter),
    };
    sort_routed(keys, route, gpu_sort, cpu_sort)
}

/// Where the GPU line of a [`RoutePolicy`] is strictly below its CPU line, over block sizes of zero bytes or more.
/// This is the rule of [`choose_route`] once the memory checks pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Crossover {
    /// The GPU is never strictly cheaper: the lines are equal, the GPU line is above, or a cost is not finite.
    Never,
    /// The GPU is strictly cheaper for every size.
    Always,
    /// The GPU is strictly cheaper above `bytes` bytes, where the lines cross.
    Above { bytes: f64 },
    /// The GPU is strictly cheaper below `bytes` bytes, where the lines cross.
    Below { bytes: f64 },
}

/// The sizes at which `gpu` is strictly cheaper than `cpu` (P10.5).
pub fn crossover(gpu: &LinearCost, cpu: &LinearCost) -> Crossover {
    let costs = [gpu.fixed_ns, gpu.ns_per_byte, cpu.fixed_ns, cpu.ns_per_byte];
    if costs.iter().any(|cost| !cost.is_finite()) {
        return Crossover::Never;
    }
    // The GPU is cheaper at x bytes when fixed + slope * x < 0, with the differences of the two lines.
    let fixed = gpu.fixed_ns - cpu.fixed_ns;
    let slope = gpu.ns_per_byte - cpu.ns_per_byte;
    if slope == 0.0 {
        return if fixed < 0.0 {
            Crossover::Always
        } else {
            Crossover::Never
        };
    }
    let bytes = -fixed / slope;
    if slope < 0.0 {
        // Cheaper for x > bytes.
        if bytes < 0.0 {
            Crossover::Always
        } else {
            Crossover::Above { bytes }
        }
    } else if bytes <= 0.0 {
        // Cheaper for x < bytes, which no size reaches.
        Crossover::Never
    } else {
        Crossover::Below { bytes }
    }
}
