# Profile of the recursion on one thread

Where the time of the CPU recursion goes on one thread (P08.1). It explains the unfavorable
[worker scaling](14-worker-scaling.md) and gives the order of the optimizations. The sort is the one of commit
`70a8f96`, and it did not change.

## Result

1. **Searches dominate.** The count and the scatter take 76% to 86% of the recursion. Each key is searched in the grid
   twice per level, and the scatter then searches the bin of the cell.
2. **The bin search is avoidable.** It costs as much as the search of the cell, about 15 to 20 ns per key, although the
   bin depends only on the cell. A table with the bin of each cell would replace it.
3. **The second level does not pay.** With a single level, the same sort takes 15% to 63% less time.
4. **The uncalibrated score does not help on one thread.** Set for one worker, it refuses every split of these inputs,
   after three counting passes that cost more than the standard sort.

## Whole recursion

Median nanoseconds per key, for 10,000,000 keys and the settings of the scaling measurements:

| Input | std | Recursion | Bounds | Count | Scatter | Planning | Leaves |
|---|---:|---:|---:|---:|---:|---:|---:|
| uniform | 44.8 | 198.5 | 17.7 | 50.3 | 101.2 | 13.9 | 10.7 |
| log-uniform | 39.8 | 180.3 | 16.8 | 46.0 | 91.9 | 11.3 | 8.9 |
| zipf | 32.6 | 193.9 | 15.6 | 77.3 | 81.7 | 7.9 | 3.7 |
| clusters | 22.1 | 131.7 | 9.2 | 55.4 | 58.0 | 2.0 | 3.6 |
| sorted | 0.8 | 155.8 | 11.7 | 43.0 | 85.5 | 10.9 | 0.8 |

"Planning" is the rest of a split: grids, partitions, score and offsets. "Leaves" is the sort of the leaves and their
copy to the primary array. The leaf sorts take a small part of the time, because the leaves are much too small: 127 keys
on average for the uniform input.

## Parts of the first split

Median nanoseconds per key for 10,000,000 keys, on the union grid with one bin per cell:

| Input | Cells | Read a key | Find its cell | Count | Find the bin of a cell | Copy to a known bin | Scatter |
|---|---:|---:|---:|---:|---:|---:|---:|
| uniform | 511 | 1.1 | 17.6 | 18.6 | 20.0 | 5.9 | 46.0 |
| log-uniform | 506 | 1.2 | 17.6 | 18.2 | 20.2 | 5.9 | 46.8 |
| zipf | 474 | 1.0 | 17.1 | 17.6 | 20.0 | 5.2 | 43.5 |
| clusters | 506 | 0.7 | 14.8 | 15.7 | 16.2 | 3.1 | 37.2 |
| sorted | 511 | 0.7 | 14.8 | 15.7 | 16.4 | 3.3 | 36.7 |

The scatter is close to the sum of its parts: find the cell, find the bin and copy. The copy itself is cheap. Its time
varies the most between repetitions, with an interquartile range up to 84% of the median.

## Effect of the settings

Median nanoseconds per key of the whole sort:

| Input | Keys | std | Base | One level | Score for one worker |
|---|---:|---:|---:|---:|---:|
| uniform | 1M | 31.9 | 142.1 | 87.0 | 90.2 |
| log-uniform | 1M | 26.8 | 136.7 | 83.4 | 91.6 |
| zipf | 1M | 25.3 | 155.9 | 116.3 | 82.7 |
| clusters | 1M | 22.8 | 137.8 | 116.8 | 86.7 |
| sorted | 1M | 0.9 | 129.5 | 68.0 | 63.8 |
| uniform | 10M | 44.8 | 198.5 | 96.7 | 106.7 |
| log-uniform | 10M | 39.8 | 180.3 | 93.6 | 100.6 |
| zipf | 10M | 32.6 | 193.9 | 118.2 | 98.4 |
| clusters | 10M | 22.1 | 131.7 | 99.3 | 72.6 |
| sorted | 10M | 0.8 | 155.8 | 57.9 | 52.0 |

- **One level** uses `max_depth = 1`. The leaves have 200,000 keys on average for 10,000,000 uniform keys, and the
  standard sort handles them faster than a second level does.
- **Score for one worker** uses `workers = 1` in the score and in the target load. Its time is the standard sort plus the
  bounds and the refused counting passes.

The score divides the cost of a split by the number of workers. This is right for a large node, which all the workers
split together. It is wrong for a small node, which one worker processes alone: the split looks 12 times cheaper than it
is. This is the most likely reason why the recursion goes too deep. The
coefficients of the score are also not calibrated.

## Consequence for P08

For 10,000,000 uniform keys and one level, the bounds, the copy and the leaves take about 42 ns per key, and the
standard sort takes 45. One search of 18 ns brings this estimate to 60 ns, without a second search or a bin search. This is
a sum of separate measurements, not a measured sort. The recursion on one thread would then still be slower than the
standard sort, so the search must also become several times faster. Proposed order:

1. Replace the bin search with a table, and keep the cells of the count for the scatter (P08.3). Keeping them needs
   memory for each key, which `MemoryPlan` must count.
2. Make the search faster, first without vector instructions (P08.3).
3. Score a node with the workers that will really process it (P08.6, added after this profile).
4. Measure again before vector instructions are added.

## Method

- Program: `crates/ralps-bench/src/bin/scalar_profile.rs`, compiled in release mode with Rust 1.98.0.
- Six inputs of u64 keys with seed 42, described with their SHA-256 in the raw files. Constant keys are only in the raw
  files, because they need no split.
- Three warm-up rounds and 10 measured rounds. Each round starts with another part.
- The profiled recursion makes the splits and the leaves of `sort_block`, which a test checks, and the oracle checks its
  output. It reads the clock a few times for each node, which adds a small time that is not subtracted.
- Machine: Intel Core i7-10850H, 6 cores and 12 threads, 16 GB of memory, Linux 6.8, governor `powersave`.

Raw results: [1,000,000 keys](../validation/p08-1-profile-1m.jsonl) and
[10,000,000 keys](../validation/p08-1-profile-10m.jsonl). To run it again:

```text
cargo run --release --locked -p ralps-bench --bin scalar_profile -- OUTPUT.jsonl 1000000
```

## Limits

- The laptop was in use. The limit of 15% for other programs could not be reached for 20 minutes, so it was set to 25%
  before these runs. One thread is measured, and other programs used 13% to 24% of the 12 processors.
- The system does not allow `perf` for normal users, so branch and cache misses were not measured. The reason why a search costs 15 to
  18 ns is therefore not known.
- Only u64 keys and one machine were tested. The frequency was not fixed. CUDA was not run.
