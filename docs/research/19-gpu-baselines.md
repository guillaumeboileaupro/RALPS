# GPU sort against the CPU sorts (P09.7)

## Result

On the development laptop, the GPU sort of P09.6 is 9 to 33 times slower than the standard sort for 1,000,000 u64
keys on five inputs, and 467 times on sorted keys. It is slower than the sequential CPU recursion on every input. The parallel CPU recursion on 12 threads is the
fastest sort on the uniform and log-uniform inputs. The GPU sort is correct on every input; it is not fast.

| Input | std ms | sequential ms | parallel-12 ms | gpu ms | gpu / std |
|---|---:|---:|---:|---:|---:|
| uniform | 23.57 | 71.93 | 14.41 | 220.81 | 9.4 |
| log-uniform | 22.65 | 74.85 | 15.99 | 254.40 | 11.2 |
| zipf | 15.64 | 94.63 | 18.89 | 305.41 | 19.5 |
| clusters | 14.77 | 100.80 | 20.85 | 487.10 | 33.0 |
| constant | 0.71 | 3.17 | 0.89 | 21.42 | 30.1 |
| sorted | 0.66 | 54.77 | 11.23 | 310.28 | 467 |

Medians of 10 repetitions after 3 warmups. Raw times, interquartile ranges and input hashes:
[p09-7-gpu-baselines-1m.jsonl](../validation/p09-7-gpu-baselines-1m.jsonl), table:
[p09-7-gpu-baselines-1m.md](../validation/p09-7-gpu-baselines-1m.md). Other programs used 4 to 14 percent of the
processors during the inputs.

## Setup

- Program: `crates/ralps-bench/src/bin/gpu_baselines.rs`, feature `gpu`, release mode, commit `763c4cc` with no
  change in the measured code.
- Machine: Intel Core i7-10850H, 6 cores and 12 threads, 16 GB, governor `powersave`; GPU Intel UHD Graphics
  (CML GT2), Mesa 23.2.1, Vulkan, an integrated GPU that shares main memory.
- Inputs: the six u64 inputs of `worker_scaling`, seed 42. The CPU sorters are timed by `measure` in a random order
  in each round. The GPU sort is timed after them on the same input: each repetition copies the input, runs
  `device_sort` with the default configuration and compares its output with the standard sort outside the timing.
- The GPU time is end to end: conversions to the ordered encoding, uploads, every pass, readbacks and the processor
  work of the recursion.

```sh
cargo run --release --locked -p ralps-bench --features gpu --bin gpu_baselines -- OUTPUT.jsonl 1000000
```

The program measures nothing and exits with status 2 when no hardware adapter has `SHADER_INT64`, or when a size
does not leave 3 GiB of memory to the system after an estimate of 256 bytes per key.

## Why the GPU sort is slow

- Each pass of each node converts the keys, uploads them, runs and reads its output back. A node larger than a leaf
  costs a bounds pass, one or two histogram passes and a scatter, each with its own transfers and submission. The
  encodings never stay on the device between passes.
- The rank of the scatter compares each key with the 255 others of its round in shared memory.
- The sorted input is the worst case relative to std, which only checks the order; the GPU sort does the same work
  as for random keys.
- The clusters input splits into more nodes, so it pays more round trips.

These costs belong to P10: keeping the keys on the device (P10.1) and measuring transfers and submissions (P10.2).

## Correction found by this measurement

The first run stopped on the log-uniform input with `the radix cells did not split a node of distinct keys`. A node
of only two adjacent encodings, such as many 7 and 8, has no boundary strictly between its bounds, and grids keep only
such boundaries, so neither the union grid nor the radix cells split it. The P09.6 claim that the radix cells always
split a node was false; its tests used 0 and 1, which fall in different regions. `device_sort` now counts the smallest
keys of such a node on the processor and fills it, and takes the radix cells of the range up to the encoding below the
largest key. `crates/ralps-gpu/tests/gpu_sort.rs` adds adjacent u64, f64 and i64 keys, an adjacent child of a larger
block and three consecutive u32 values.

## Limits

- One size, 1,000,000 keys, and u64 keys only. Larger sizes need more memory than the laptop keeps free.
- One machine with an integrated GPU, so the transfers copy within main memory; a discrete GPU would add PCIe
  transfers and offer more compute.
- No CUDA, CUB or Onesweep baseline, because the laptop has no NVIDIA GPU.
