# Faster cell search on one thread

Effect of P08.3 on the recursion on one thread. The [scalar profile](15-scalar-profile.md) found that the count and the
scatter take most of the time, and that the scatter searches the bin of a cell as long as the cell itself. P08.3 changes
both searches. The result of the sort does not change.

## Result

1. **The scatter takes about half as long.** On 1,000,000 keys, it goes from 49 to 70 ns per key to 28 to 32 ns.
2. **The whole recursion is 12% to 41% faster,** depending on the input. It is still 3.6 to 6.9 times slower than
   the standard sort on random inputs.
3. **The bin search is gone.** Reading the bin of a cell in a table costs 1.4 to 2.2 ns per key, against 13 to 16 ns for
   the search.
4. **The cell search gains only on some inputs.** It is 14% to 30% faster on uniform, log-uniform and sorted keys, and
   about as slow as before on the zipf and cluster inputs. About 5 ns per key go to finding the region of the key before
   the search.

## Changes

- **Bin of a cell.** `Partition` keeps the bin of each cell in a table, so `bin_of_cell` reads it instead of searching.
- **Cell of a key.** A region grid with enough cells has an index of buckets. The bucket of a key depends on its distance
  to the region minimum: one bucket per value for small distances, and then 64 buckets for each power of two. The
  buckets keep the order of the keys, so a key needs to be compared only with the boundaries of its bucket. In the
  uniform and Zipf-like grids checked with a separate program, a bucket held at most 3 boundaries. The search counts the boundaries at or below the key among a fixed number
  of boundaries, without a branch that depends on the key. A grid whose buckets hold more than 8 boundaries uses a
  bisection of the bucket.
- **Memory.** The index has at most 8 entries of 4 bytes per cell, and the bin table one word per cell. `MemoryPlan`
  counts both, which adds at most 40 bytes per cell to the metadata of a node.
- The cells found by the count are not kept for the scatter, which therefore searches every key again. Keeping them
  would save this search, but would add 2 to 4 bytes per key.

## Whole recursion

Median nanoseconds per key, for 1,000,000 keys, before and after P08.3, in the same run:

| Input | std | Before | After | Change | Count before | Count after | Scatter before | Scatter after |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| uniform | 22.9 | 130.6 | 82.8 | -37% | 34.3 | 27.2 | 69.7 | 29.6 |
| log-uniform | 19.9 | 109.9 | 79.4 | -28% | 29.7 | 25.9 | 59.4 | 29.7 |
| zipf | 16.2 | 134.2 | 107.0 | -20% | 59.8 | 57.1 | 56.0 | 31.5 |
| clusters | 15.3 | 121.5 | 106.3 | -12% | 52.8 | 57.9 | 49.1 | 29.3 |
| sorted | 0.8 | 113.6 | 67.6 | -41% | 32.7 | 24.7 | 65.4 | 27.7 |

The count of the zipf and cluster inputs does not improve, like the search of their cells in the first split below. The
reason was not measured.

## Parts of the first split

Median nanoseconds per key for 1,000,000 keys, on the union grid with one bin per cell:

| Input | Find the cell before | after | Find the bin before | after | Scatter before | after |
|---|---:|---:|---:|---:|---:|---:|
| uniform | 16.3 | 11.4 | 15.1 | 1.4 | 42.6 | 14.7 |
| log-uniform | 14.8 | 12.7 | 13.4 | 1.7 | 38.5 | 17.0 |
| zipf | 16.2 | 16.0 | 15.7 | 2.2 | 42.3 | 19.0 |
| clusters | 16.0 | 15.4 | 14.3 | 2.2 | 39.0 | 18.3 |
| sorted | 15.7 | 11.2 | 15.4 | 1.6 | 38.7 | 13.8 |

A separate test program, outside the kept runs, timed the search of 1,000,000 Zipf-like keys in a region grid alone at
14 ns per key, against 19 ns for a bisection. Through the grid of the block, the same search took 5 to 6 ns more,
spent in finding the region of the key. This program is not part of the repository, and its times are indicative.

## With one level

Median nanoseconds per key with `max_depth = 1`:

| Input | Before | After | After / std |
|---|---:|---:|---:|
| uniform | 74.5 | 49.4 | 2.2 |
| log-uniform | 69.0 | 52.9 | 2.7 |
| zipf | 101.0 | 82.9 | 5.1 |
| clusters | 102.1 | 93.9 | 6.2 |

With one level, the recursion is still 2 to 6 times slower than the standard sort.

## 10,000,000 keys, rejected run

This run broke the rule: other programs used 18% to 35% of the processors for uniform, log-uniform and zipf keys, and 55%
to 80% for the cluster and sorted inputs. Its times are only an indication, and the last two rows are the least
reliable.

| Input | Load before / after | std | Before | After | Change | Scatter before | Scatter after |
|---|---:|---:|---:|---:|---:|---:|---:|
| uniform | 18.2% / 29.5% | 37.7 | 165.4 | 133.0 | -20% | 86.2 | 47.0 |
| log-uniform | 27.7% / 29.4% | 39.1 | 178.1 | 122.4 | -31% | 92.1 | 44.0 |
| zipf | 29.2% / 34.4% | 28.1 | 166.3 | 136.1 | -18% | 73.3 | 40.8 |
| clusters | 80.3% / 78.1% | 60.9 | 317.7 | 227.8 | -28% | 134.2 | 76.8 |
| sorted | 55.4% / 63.9% | 3.6 | 224.4 | 188.7 | -16% | 116.4 | 75.3 |

It agrees with the kept run: the scatter takes about half as long, and the recursion stays several times slower than the
standard sort.

## Consequence for P08

The next costs, in order: the second search of each key in the scatter, the search of the region of a key, and the
depth of the recursion, which P08.6 addresses. Vector instructions would need `unsafe` code, which every crate forbids
(P08.2).

## Method

- Program: `crates/ralps-bench/src/bin/scalar_profile.rs` of P08.1, compiled in release mode with Rust 1.98.0, without
  change. The code before is commit `9c9baa9`, and the code after is the same commit with the P08.3 changes. Both
  programs ran one after the other, for each size.
- The inputs, repetitions and settings are those of P08.1.
- Rule fixed in advance: a run is kept only if other programs used less than 25% of the processors for every input,
  for both programs.
- Machine: the laptop of P08.1, in use.

Raw results: [before](../validation/p08-3-cells-before-1m.jsonl) and [after](../validation/p08-3-cells-after-1m.jsonl)
for 1,000,000 keys, and the rejected run for 10,000,000 keys, [before](../validation/p08-3-rejected-before-10m.jsonl)
and [after](../validation/p08-3-rejected-after-10m.jsonl).

## Limits

- 13 runs for 1,000,000 keys were rejected before the kept one. In the kept run, other programs used 15.0% to 22.5% of
  the processors.
- No run for 10,000,000 keys could be kept. The rejected run is reported only as an indication.
- The system does not allow `perf`, so branch and cache misses were not measured.
- Only u64 keys and one machine were tested. The frequency was not fixed. CUDA was not run.
