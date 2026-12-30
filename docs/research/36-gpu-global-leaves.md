# Sort the cells just above the GPU leaf capacity in global memory (P13.4)

## Result

With `DeviceSortOptions::global_leaf_keys` set to 16,384, `device_sort_with` no longer splits a node slightly above
the leaf capacity of the device (4,096 keys on the Intel UHD). It sorts it in global memory, in the same submission as
the other leaves. The jump of the GPU time at 1,048,576 keys is gone:

| Keys | Submissions, before | after | GPU ms, before | after | GPU over `std`, before | after |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000,000 | 4 | 4 | 190.6 | 213.2 | 7.4 | 10.7 |
| 1,048,576 | 316 | 4 | 1,045.6 | 259.7 | 46.7 | 12.0 |
| 2,097,152 | 751 | 4 | 2,638.2 | 593.4 | 55.0 | 13.2 |

This is the remedy for N5 of the [negative results](30-negative-results.md) as far as the jump goes: 4 submissions
at every measured size. The GPU sort is still 10 to 13 times slower than `std` and slower than 12 CPU workers at every
size, so the router still sends every block to the CPU. At 1,000,000 keys no cell exceeds the capacity, both runs take
the same path, and the difference is noise between the runs.

The option is off by default (0), so `device_sort` and the earlier results are unchanged.

## Contract

- `DeviceSortOptions { global_leaf_keys }`: a node above the leaf capacity and of at most `global_leaf_keys` keys is a
  global leaf. A value at or below the capacity, including 0, changes nothing. `device_sort` is `device_sort_with` with
  the default options.
- The global leaves are sorted by a bitonic network in the buffer of the keys, with one dispatch per step and every
  leaf in each dispatch. Every comparison puts the smaller encoding first: the first step of each merge compares a key
  with its mirror in its block, the next ones with the key `stride` positions later. Padding a leaf up to a power of
  two with the largest encoding sorts it, and a comparison with a padding key never swaps, so the padding is skipped.
  The keys are ordered encodings, so the output is the one of `reference_sort` bit for bit.
- When there is a global leaf, the leaves of shared memory and the global leaves are sorted in one submission, and
  the pipeline of the network is compiled once. Without a global leaf the earlier pass runs unchanged.
- `DeviceSortStats::global_leaves` counts them. `DeviceMemoryPlan` adds the table of the global leaves and one uniform
  per step of the largest network the keys allow, so the plan stays an upper bound.
- Errors are those of the leaf sort: positions and pairs that do not fit in u32 are `TooLarge`, and a device error
  is `Check`; the keys are then unchanged.

## Measurement

Both runs are at commit e3b6f67 with a clean tree, on the Intel UHD Graphics, with the 10 repetitions after 3
warmups of `gpu_crossover` and `MALLOC_ARENA_MAX=1`.

```sh
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --features gpu --bin gpu_crossover -- \
  docs/validation/p13-4-gpu-before.jsonl 1000000 1048576 2097152
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --features gpu --bin gpu_crossover -- \
  --global-leaf-keys 16384 docs/validation/p13-4-gpu-after.jsonl 1000000 1048576 2097152
```

Raw results: [before](../validation/p13-4-gpu-before.jsonl) ([table](../validation/p13-4-gpu-before.md)) and
[after](../validation/p13-4-gpu-after.jsonl) ([table](../validation/p13-4-gpu-after.md)). Other programs used 14.2 %
to 24.3 % of the machine in the first run, and 3.8 % to 24.2 % in the second.

A first run with the option was discarded and is not in the repository: during its 2,097,152-key cell another
program used 93.3 % of the machine, and the time of `std` itself rose from 47.9 to 118.6 ms. It was run again once
that program had finished. Its counts were the same as in the kept run (4 submissions, 104 and 249 global leaves).

The submissions are counted, not timed, so they do not depend on the load. At 1,048,576 keys the union grid of the
root leaves 104 cells above 4,096 keys, each of at most 16,384 keys; at 2,097,152 keys, 249. Each used to be split by
a whole union grid in three submissions. The value 16,384 (four times the capacity) was chosen to hold these cells;
it was not tuned.

## Verification

- `crates/ralps-gpu/tests/global_network.rs` (runs in CI, no GPU): the index arithmetic of the shader on the
  processor. By the 0-1 principle, every sequence of zeros and ones of up to 14 keys is sorted, so the network sorts
  any sequence of those lengths; lengths around powers of two up to 12,289 keys are also checked.
- `crates/ralps-gpu/tests/gpu_global_leaves.rs` (needs a GPU, ignored by default): blocks of capacity + 1 to four
  times the capacity are one global leaf in one submission, for u64, f64 with NaN payloads and both zeros, i32 and
  repeated keys; the limit is inclusive; at or below the capacity the option changes nothing; at 1,048,576 keys the
  submissions drop from 280 to 4; the device memory stays within the plan.
- The other GPU tests pass on the Intel UHD with the code of the task.
- Mutation testing by hand: 10 of 12 mutants are killed. The survivors do not change the result: swapping equal
  encodings, which have equal bits, and removing the uniforms of the network from the memory plan, which the slack
  of the plan still covers at the tested sizes. Output: [p13-4-gpu-checks.txt](../validation/p13-4-gpu-checks.txt).

## Limits

- One integrated GPU, one input (uniform u64) and one run of each setting.
- The network uses global memory for every step, also for the steps that would fit in shared memory; a merge of
  sorted runs of shared memory could need fewer passes.
- A node above `global_leaf_keys` is still split by a whole union grid.
- The GPU stays slower than the CPU at every measured size, so this removes a jump, not the loss.
