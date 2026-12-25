# Routing between the GPU and the CPU (P10.4)

## Result

`choose_route` decides where one block is sorted before anything runs, following the hardware routing of METHOD.md.
`hybrid_sort` then runs `device_sort` or the CPU sort that the caller gives. A GPU sort that fails leaves the keys
unchanged, and the CPU sorts them.

With the costs measured on the development laptop, the GPU is never chosen. For 1,000,000 u64 keys it takes about
250 ms ([transfer and launch costs](20-gpu-costs.md)), and the standard sort takes 23.6 ms
([GPU baselines](19-gpu-baselines.md)). Both costs grow with the bytes, so no size changes the answer.

## Contract

The checks come in this order, and the first one that fails gives the reason (`CpuReason`):

1. A device is given; otherwise `NoDevice`.
2. `DeviceMemoryPlan::new` accepts the sort within the limits of the adapter (P10.3); otherwise `TooLarge` with its
   error.
3. The plan fits in `RoutePolicy::available_device_bytes`; otherwise `OutOfMemory` with its error. Exactly the
   planned bytes are enough.
4. The GPU estimate is strictly lower than the CPU estimate; otherwise `Cheaper` with both estimates. A tie, or an
   estimate that is not a number, keeps the block on the CPU.

The estimates are `LinearCost` lines of the bytes of the block (`keys × size_of::<K>()`), so 250,000 u32 keys cost
the same as 125,000 u64 keys. The caller gives both lines in `RoutePolicy`; no costs are built into the crate.

`sort_routed` takes the GPU sort and the CPU sort as functions:
- On `Route::Gpu`, a GPU sort that succeeds returns its `DeviceSortStats`, and the CPU does not run.
- A GPU sort that fails must leave the keys unchanged, as `device_sort` does. The CPU then sorts them, and the route
  becomes `Cpu(GpuFailed(error))`.
- On `Route::Cpu`, the GPU never runs.

`ralps-gpu` must not depend on the CPU crate, so the CPU sort is a parameter. The `ralps` crate, which routes between
backends (ARCHITECTURE.md), can pass the parallel CPU recursion.

## Checks

- `tests/route_contract.rs` (no GPU):
  - the order of the reasons, on an adapter with a 128 MiB binding;
  - the exact memory boundary and its error;
  - the cost crossover at 125,000 u64 keys and 250,000 u32 keys, ties, NaN, and the laptop costs from 0 to
    16,000,000 keys;
  - the fallback with a fake GPU sort that fails (the CPU runs once, the failure is reported, the keys equal
    `reference_sort`);
  - a fake GPU sort that succeeds (the CPU does not run);
  - a CPU route that never calls the GPU;
  - `hybrid_sort` without a device.
- 11 of 11 mutants of `route.rs` and of `LinearCost::estimate_bytes` are killed.
- `tests/gpu_route.rs`, ignored by default, runs on the Intel UHD and on llvmpipe. Three policies are tried: the GPU
  cheaper, 1 MiB of device memory, and the laptop costs. For each policy it uses u64, f64 (with NaN payloads and
  -0.0) and i32 keys, at 100,003 keys and at 1,000,003 keys (200,003 on llvmpipe). It checks:
  - the expected route;
  - a result equal to `reference_sort` bit for bit;
  - GPU statistics exactly when the CPU did not run.
- All the GPU tests pass on both adapters: [p10-4-routing.txt](../validation/p10-4-routing.txt).

## Limits

- The fallback after a real GPU failure is tested only with a fake GPU sort. No device error could be caused on
  purpose once the plan has accepted the sort.
- The routing is per block, with fixed cost lines. The crossover, where the GPU would win, is P10.5's to measure.
  On this laptop it does not exist.
- The host memory of the GPU sort is not in the decision (P10.3).
