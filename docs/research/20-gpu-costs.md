# Transfer and launch costs on the GPU (P10.2)

## Result

On the development laptop, the copies and the submissions of `device_sort` explain about a quarter of its time for
1,000,000 u64 keys. The GPU sort takes about 250 ms. A model built from the measured transfer and launch costs gives
66 to 71 ms. Most of the rest is time spent waiting for the device to finish the passes (152 ms) and work on the
processor between passes (70 to 84 ms).

| Part of one `device_sort` of 1,000,000 uniform u64 keys | Run 1 ms | Run 2 ms |
|---|---:|---:|
| recording and submitting the passes (`record_ns`) | 11.3 | 14.3 |
| waiting for the device and the mapping of the results (`wait_ns`) | 152.6 | 152.3 |
| processor work between passes (the rest) | 70.1 | 83.8 |
| total of the last repetition | 233.9 | 250.4 |
| median of 10 repetitions | 251.5 | 250.6 |
| estimate from the counters and the measured costs | 70.8 | 66.3 |

The sort submits 4 command buffers, compiles 11 pipelines, uploads 50,273,104 bytes (6.3 times the 8,000,000 bytes
of the keys) and reads back 16,252,092 bytes (2 times). Each pass converts and uploads the keys again. P10.1 keeps
the keys on the device, but `device_sort` does not use it yet.

Run 1 is the evidence: [p10-2-gpu-costs-1m.jsonl](../validation/p10-2-gpu-costs-1m.jsonl) and its table
[p10-2-gpu-costs-1m.md](../validation/p10-2-gpu-costs-1m.md). Run 2 used the same binary at the same commit, a few
minutes later, and was not kept. Its numbers are copied here to show how far the results move between runs.

## Costs

| Operation | Run 1 median | Run 2 median |
|---|---:|---:|
| launch of an existing pipeline | 1,894 µs | 87 µs |
| dispatch that compiles its pipeline | 1,983 µs | 120 µs |
| upload of 8 bytes to 1 MiB | 1.5 to 2.0 ms | similar |
| upload of 64 MiB | 57.3 ms (1.17 GB/s) | 59.0 ms |
| download of 8 bytes to 4 MiB | 1.9 to 2.5 ms | 0.4 to 1.9 ms |
| download of 64 MiB | 77.6 ms (0.84 GB/s) | 81.0 ms |

- Launch latency is bimodal. In run 1 the fastest launch took 74 µs and the median 2.0 ms. In run 2 the median was
  87 µs. The Intel UHD also composites the desktop (gnome-shell, and Firefox was busy during run 1), so one
  submission can wait behind the display's work. A launch cost is therefore a range, 0.1 to 2 ms, not one number.
- Below about 1 MiB, the time of a copy does not depend on its size. It is the cost of one submission and one wait,
  1.5 to 2.5 ms. The line fitted to the small downloads has a negative slope, and `LinearCost::fit` refuses it with
  `NonPositiveSlope`.
- Above 1 MiB, the copies run at 0.8 to 1.2 GB/s. That is well below main-memory bandwidth, although the buffers of
  an integrated GPU live in main memory. The time grows faster than linearly between 4 and 64 MiB, so the fixed part
  of the large fits comes out negative. Only the slope (ns per byte) is used.

## What this means for routing (P10.4)

- On this GPU, every pass that waits for the device costs at least about 0.1 to 2 ms. A block smaller than a few
  hundred thousand keys cannot pay this back: at 1,000,000 keys the standard sort takes 23.6 ms
  ([GPU baselines](19-gpu-baselines.md)).
- At most a quarter of the time is copies and launches. Keeping the keys on the device (P10.1) would remove part of
  the 50 MB of uploads, but not the 152 ms of waiting or the 70 to 84 ms of processor work between passes. The
  counters do not tell device compute apart from copies inside `wait_ns`.

## Method

- Program: `crates/ralps-bench/src/bin/gpu_costs.rs`, feature `gpu`, release mode, commit `88ea3b0` with no change
  in the measured code.
- Machine: Intel Core i7-10850H, 16 GB, governor `powersave`. GPU: Intel UHD Graphics (CML GT2), Mesa 23.2.1,
  Vulkan. About 6 GiB of memory was available.
- Launches: 30 dispatches of an empty shader, each followed by a wait. Each is timed once with a pipeline that
  already exists and once with a new one.
- Copies: 9 sizes from 8 bytes to 64 MiB, in a shuffled order, after 3 warmup rounds, with 10 repetitions each.
  `time_upload` writes a buffer and waits. `time_download` copies a device buffer into a mappable one, maps it and
  checks the bytes.
- Models: `LinearCost::fit` fits a least-squares line through the median time of each size.
  - The small model is fitted on 8 bytes, 16 KiB and 256 KiB, and checked on 1 KiB and 64 KiB.
  - The large model is fitted on 1, 16 and 64 MiB, and checked on 4 MiB.
  - At least two sizes and a positive slope are required.
- Breakdown: a transfer whose large fit is refused has no estimate (`null` in the JSON), and neither has the total.
  The counters of `GpuDevice` count each pass's submissions, compiled pipelines, uploaded and read-back
  bytes, the time spent recording and submitting, and the time spent waiting. The `time_*` functions are not counted.
  The estimate is: submissions × launch, pipelines × (dispatch − launch), and bytes × the slope of the large model.

```sh
cargo run --release --locked -p ralps-bench --features gpu --bin gpu_costs -- OUTPUT.jsonl 1000000
```

## Checks

- `tests/cost_contract.rs` (no GPU):
  - an exact line is recovered;
  - slow repetitions do not move the line;
  - an even number of repetitions takes the mean of the two middle values;
  - a single size or a flat line is an error.
- Mutation check: 10 of 11 mutants of `costs.rs` are killed. The NaN check of the slope survives, but it is an
  equivalent mutant: the times are integers and there are at least two distinct sizes, so the slope is never NaN.
  See [p10-2-gpu-costs-mutations.txt](../validation/p10-2-gpu-costs-mutations.txt).
- `tests/gpu_costs.rs`, ignored by default, runs on the Intel UHD and on llvmpipe. It checks that:
  - every timing is positive;
  - the 1 to 32 MiB fit is accepted;
  - sizes 0 and 13 are rounded;
  - `u64::MAX` bytes, and one u64 more than the largest buffer, are `GpuError::TooLarge` before any allocation;
  - the four timing functions and `LaunchPipeline::new` leave the counters unchanged;
  - a leaf sort of 10 full leaves counts 1 submission, 1 pipeline, 8 bytes per key read back, and the keys plus 96
    bytes uploaded;
  - its recording and waiting times are positive and no longer than the sort.

  All the GPU tests pass on both adapters at `ee92683`: [p10-2-gpu-tests.txt](../validation/p10-2-gpu-tests.txt).
- The fixes after the review, at `ee92683`, do not touch what was measured at `88ea3b0`. The counters of each sort
  are read around that sort, so the calibration never entered them. A missing estimate is now written as `null`,
  but no fit failed in the runs above. The size check reads one limit of the device.

## Limits

- One integrated GPU that also drives the display. A discrete GPU has PCIe copies, and its costs differ in kind.
- Not done:
  - no CUDA run;
  - no time on the device from timestamp queries, so device compute is not separated from copies;
  - no run on an idle desktop.
