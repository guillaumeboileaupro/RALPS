# Raw timings and hardware (P11.4)

## Result

`raw_timings` writes one JSON line per measured repetition with every field of BENCHMARKS.md, and the machine,
the build and the GPU on its header lines. Then it reads the file again and checks it. On the development laptop, at
commit `e9fec2d` with no change in the sorted code, it wrote and checked 1,820 repetition lines:
- 26 inputs: the 13 inputs of the P11 matrices, for u64 and f64 keys, 1,000,000 keys each;
- 7 sorters: `std`, sequential, parallel with 1, 2, 4, 8 and 12 workers;
- 10 repetitions each.

There was no missing field, no invalid output and no missing line.

Median over the 13 inputs of the median time in ms, 1,000,000 keys:

| Key | std | sequential | parallel-1 | parallel-2 | parallel-4 | parallel-8 | parallel-12 |
|---|---:|---:|---:|---:|---:|---:|---:|
| u64 | 13.7 | 65.8 | 66.8 | 35.4 | 19.0 | 15.0 | 14.4 |
| f64 | 35.1 | 104.8 | 107.3 | 56.6 | 30.4 | 22.2 | 20.4 |

With 12 workers the recursion beats `std` on 5 of 13 u64 inputs and 6 of 13 f64 inputs.

On u64 keys, the medians of the 91 cells are 0.84 to 1.31 times those of the [scaling matrix](25-scaling-matrix.md)
at the same size (median 1.09), a day earlier on the same machine. That run-to-run spread is larger than most
differences between neighbouring worker counts, and is the input of P11.5. Within one cell, the coefficient of
variation of the 10 repetitions has a median of 10 % and reaches 87 % for `std` on constant u64 keys, which take
0.7 ms.

Raw results: [p11-4-raw-timings.jsonl](../validation/p11-4-raw-timings.jsonl). Output of the self-check:
[p11-4-raw-timings-check.txt](../validation/p11-4-raw-timings-check.txt). Checks, the refused first run and the
commands: [p11-4-raw-timings-checks.txt](../validation/p11-4-raw-timings-checks.txt).

## What is recorded

| BENCHMARKS.md field | Where | On this laptop |
|---|---|---|
| commit, compiler, OS, seed, settings | environment line | `e9fec2d`, rustc 1.98.0, Linux 6.8.0, seed 42 |
| flags | `build`: profile, opt level, debug, target, `RUSTFLAGS`, from the build script | release, 3, false, x86_64-unknown-linux-gnu, none |
| CPU topology | `hardware.cpu`: model, logical processors, sockets, cores, threads per core, vector extensions | i7-10850H, 12, 1, 6, 2, sse4_2 and avx2 |
| caches | `hardware.caches_of_cpu0`: level, type, size, processors sharing it | 32 KiB L1d and L1i, 256 KiB L2 per core, 12 MiB L3 for all |
| RAM, governor, frequency | `hardware` | 15.2 GiB, powersave, 2.7 to 5.1 GHz |
| GPU, driver | `hardware.drm_cards` (sysfs) and `hardware.wgpu_adapters` (with `--features gpu`) | i915 card 0x8086:0x9bc4; Intel UHD Graphics (CML GT2), Mesa 23.2.1, and llvmpipe |
| VRAM | `vram_bytes` of each card, when the driver gives it | null: the integrated GPU uses main memory |
| energy | `hardware.energy_counter` and `energy_uj` per input, from RAPL | null: the counter is readable by root only |
| dtype, n, input hash | each repetition line and the manifest line | |
| worker count, repetition, elapsed_ns, validity | each repetition line | |
| peak_bytes | VmHWM after a reset before each input, with `resident_before_bytes` | 87 to 88 MB |
| phase times, passes | 10 `root_split` lines per input: bounds, count, count passes, scatter | |
| splits, leaves, largest leaf | one `recursion` line per sorter and input | |
| load of other programs | `other_programs_percent` per input | median 5.4 %, at most 16 % |

A value that the system does not give is written as `null` with the reason, never estimated.

## Verification

`tests/hardware_record.rs` checks the parsers on synthetic files:
- `/proc/cpuinfo` of one and two sockets, with and without SMT, an ARM file, and broken counts;
- sysfs sizes, processor lists and cache directories with a broken entry and a gap;
- DRM cards with connectors and render nodes to skip, a driver link and VRAM;
- `VmHWM` units, and an unreadable or broken energy counter;
- JSON escapes;
- `missing_fields` on nested objects, arrays, escaped quotes and non-objects.

One test allocates 64 MiB and checks that the peak of the process follows it after a reset. The tests kill 20 of 20
mutants.

The first run at `927a48e` refused every input for lack of memory, as it should, but exited with status 0 and
reported no problem. Since `e9fec2d` a run that measures nothing fails.

## Limits

- `peak_bytes` is the peak of the whole process during an input. A reset sets it to the resident memory at that
  time, which includes the heap that earlier inputs left with the allocator (61 to 87 MB here), so it is shared by
  the sorters of the input and does not separate them. The rise during an input was 0.1 to 26 bytes per key.
- The run used one malloc arena (`MALLOC_ARENA_MAX=1`), to keep the 3 GiB reserve, as the scaling matrix did.
- No energy and no VRAM on this laptop. No load balance across workers (coefficient of variation, maximum load):
  the pool does not report the keys of each worker.
- One machine, one size and one run. No confidence intervals (P11.5).

## Run again

```sh
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --features gpu --bin raw_timings -- OUTPUT.jsonl
```

The output file must not exist. Sizes can be given after it. Without `--features gpu` the wgpu adapters are
recorded as unavailable.
