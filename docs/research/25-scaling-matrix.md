# Distribution and scaling matrix (P11.2)

## Result

The parallel recursion with 12 workers is faster than the standard sort only from 1,000,000 keys, and not on every
input: at 10,000,000 keys it wins on uniform, log-uniform, normal, lognormal, exponential
and constant keys, by 1.38 to 1.71 times, and loses on the seven others. On sorted keys it is 13 times slower,
because the standard sort detects the order and the recursion does not. From 1 to 12 workers the recursion gets
3.8 to 5.6 times faster at 10,000,000 keys. Below 1,000,000 keys every sorter of the project is slower than the
standard sort on every input.

The run was on the development laptop, at commit `a252f98` with no change in the sorted code. Sizes of 100,000,000
keys did not run: with the 3 GiB reserve they need 9.0 GiB and 4.1 GiB were available.

Median speedup over `std`, the median over the 13 inputs:

| Keys | sequential | parallel-1 | parallel-2 | parallel-4 | parallel-8 | parallel-12 | inputs where parallel-12 wins |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.73 | 0.46 | 0.44 | 0.40 | 0.28 | 0.40 | 0 of 13 |
| 10,000 | 0.12 | 0.12 | 0.12 | 0.12 | 0.12 | 0.12 | 0 of 13 |
| 100,000 | 0.16 | 0.16 | 0.24 | 0.25 | 0.25 | 0.26 | 0 of 13 |
| 1,000,000 | 0.15 | 0.15 | 0.28 | 0.52 | 0.68 | 0.73 | 5 of 13 |
| 10,000,000 | 0.19 | 0.20 | 0.35 | 0.60 | 0.85 | 0.92 | 6 of 13 |

10,000,000 keys, median of 10 repetitions. The leaves are those of the parallel recursion with 12 workers:

| Input | std ms | 1 worker ms | 12 workers ms | std / 12 workers | 1 worker / 12 workers | leaves |
|---|---:|---:|---:|---:|---:|---:|
| uniform | 229.7 | 560.0 | 136.2 | 1.69 | 4.11 | 50 |
| log-uniform | 229.4 | 556.6 | 137.9 | 1.66 | 4.04 | 50 |
| normal | 228.7 | 578.1 | 134.0 | 1.71 | 4.32 | 55 |
| lognormal | 179.3 | 545.0 | 129.3 | 1.39 | 4.22 | 61 |
| exponential | 226.4 | 784.2 | 163.9 | 1.38 | 4.78 | 104 |
| pareto | 55.6 | 472.4 | 119.5 | 0.46 | 3.95 | 14 |
| zipf | 149.4 | 765.2 | 161.6 | 0.92 | 4.73 | 44 |
| multimodal | 152.8 | 884.9 | 167.0 | 0.91 | 5.30 | 256 |
| duplicates | 39.8 | 600.9 | 135.0 | 0.29 | 4.45 | 3 |
| constant | 8.2 | 29.6 | 5.3 | 1.56 | 5.61 | 1 |
| clusters | 103.8 | 762.0 | 152.6 | 0.68 | 4.99 | 18 |
| sorted | 8.2 | 425.8 | 106.5 | 0.08 | 4.00 | 50 |
| reverse | 18.3 | 439.4 | 116.0 | 0.16 | 3.79 | 50 |


Raw results, one line per input and sorter with the manifest and the 10 measured times:
[p11-2-scaling-matrix.jsonl](../validation/p11-2-scaling-matrix.jsonl). Table of every cell:
[p11-2-scaling-matrix.md](../validation/p11-2-scaling-matrix.md). Checks, memory and runs:
[p11-2-scaling-checks.txt](../validation/p11-2-scaling-checks.txt).

## Matrix

- Keys: u64.
- Inputs: the eleven distributions of the [correctness matrix](24-correctness-matrix.md) in generated order, and
  uniform keys in ascending (sorted) and descending (reverse) order, seed 42.
- Sizes: 1,000 to 100,000,000 keys by powers of ten. 1,000,000,000 keys, the end of the range of BENCHMARKS.md, was
  not tried: its keys alone take 7.5 GiB.
- Sorters: `std` (the unstable sort of the standard library), the sequential recursion of `ralps-core` and the
  parallel recursion of `ralps-cpu` with 1, 2, 4, 8 and 12 workers. 16 to 64 workers exceed the 12 logical
  processors. All use the settings of [worker scaling](14-worker-scaling.md): grid of 256 intervals, nodes of 4,096
  keys, chunks of 65,536 keys, depth 8.
- Protocol: `measure`, with 3 warmups and 10 measured repetitions in a random order per round. Each output is
  checked against the bits of the reference sort outside the timed region. The processor time used by other
  programs is recorded per input.
- No GPU: the [crossover](23-gpu-crossover.md) measured the GPU slower than the CPU from 256 to 2,000,000 keys, and
  1,048,576 keys already took 1.2 s.

## Memory

Before each input, `scaling_matrix` reads `MemAvailable` and runs the input only if its estimated need leaves 3 GiB
to the system (`host_run_fits`). An input that does not fit is written as a `not_run` line with the needed and
available bytes.

The estimate depends on the allocator. With the default glibc allocator, the arenas of the worker threads keep the
buffers they free: 2,000,000 keys peaked at 436 MB, about 190 bytes per key. With one arena
(`MALLOC_ARENA_MAX=1`) the same run peaked at 69 MB, about 33 bytes per key. The estimate is 256 bytes per u64 key by
default and 64 with one arena. With the default allocator 10,000,000 keys would not have kept the reserve, so the
matrix ran with one arena; it peaked at 351 MB.

A control run of 1,000,000 keys with the default allocator gave medians from 0.80 to 1.25 times those with one arena
(median 1.03 over 91 cells; [raw data](../validation/p11-2-default-allocator-1m.jsonl), [table](../validation/p11-2-default-allocator-1m.md)).
The allocator does not explain the results.

## Verification

- `tests/scaling_matrix.rs` checks:
  - the numbers of workers for 1 to 64 processors;
  - the memory need at its boundary (one byte less fails), for keys of 4 and 8 bytes and for both allocators;
  - empty inputs, unknown memory and saturation;
  - the speedup, including zero, negative and non-finite times.

  It kills 10 of 10 mutants of `matrix_plan.rs`.
- Each measured output equals the reference output; a wrong output would be written as an `error` line and make the
  program exit with status 1. No input failed.

## Reading the results

- At 10,000,000 keys the recursion makes one split (two on exponential keys, none on constant keys) and 1 to 256
  leaves. On 9 of the 13 inputs the largest leaf that needs a sort has about 228,000 keys (222,000 on clusters).
  One split and parallel leaf sorts do the work; deeper recursion is rare with these settings.
- Pareto, Zipf, duplicates and clusters put many keys in few cells, so a few large leaves limit the parallel part,
  and `std` is fast on their repeated keys.
- Sorted and reverse inputs pay a full split and leaf sorts while `std` runs in linear time. A presortedness check
  before the split recovers them; it was added after this run by P13.1 ([presorted input](33-presorted-input.md)).
- Between 10,000 and 100,000 keys every sorter of the project is 4 to 8 times slower than `std`. 10,000 keys exceed
  the node threshold, so one split runs, and its cost is not repaid at that size. A size threshold below which the standard
  sort runs was added after this run by P13.2 ([standard threshold](34-standard-threshold.md)).

## Limits

- One machine, one run. Other programs used up to 50 % of the processors during inputs of 1,000 keys, where a
  measurement lasts a few milliseconds and the processor time has a granularity of 10 ms; at 10,000,000 keys they
  used at most 3 %.
- The CPU governor was `powersave`. The times are not comparable with those of [worker scaling](14-worker-scaling.md),
  which ran at an earlier commit.
- Only u64 keys. No confidence intervals (P11.5), no external baselines and no energy.
- 100,000,000 keys need more free memory, and 1,000,000,000 keys a larger machine.

## Run again

```sh
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --bin scaling_matrix -- OUTPUT.jsonl > OUTPUT.md
```

The output file must not exist. Sizes can be given after it.
