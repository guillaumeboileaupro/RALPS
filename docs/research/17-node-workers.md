# Score of a node with its own workers

Effect of P08.6 on the recursion on one thread. The [scalar profile](15-scalar-profile.md) found that the score divides
the cost of a small node by all the workers, although one worker processes it, so the recursion splits too deep. P08.6
gives each node the workers that process it. The output of the sort does not change, and the splits still do not depend
on the schedule.

## Result

1. **Only the root is split now.** For 10,000,000 uniform keys, the recursion makes 1 split and 50 leaves instead of
   1,686 splits and 78,771 leaves.
2. **The sort is 5% to 56% faster,** depending on the input and the size. On random inputs, it is still 2.4 to 6.5
   times slower than the standard sort on one thread.
3. **The children are still counted before they are refused.** A child within the limit has one worker, and with the
   default coefficients the score of one worker never accepts a split. The recursion still counts each child before it refuses
   it. On 1,000,000 uniform keys, the sort takes 72.8 ns per key, against 52.6 ns with one level.

## Rule

A node with more keys than the overload limit of its block is split by all the workers, and its children are spread
over them. Any other node is one task: one worker splits it and sorts all its children. The score of a node therefore
has all the workers above the limit and one worker otherwise. This is the rule of the parallel schedule of P07.4, so it
depends only on the sizes. `CostModel::for_node` applies it.

## Whole recursion

Median nanoseconds per key on one thread, with the settings of the earlier profiles (12 workers in the score, k = 4):

| Input | Keys | std | Before | After | Change | Splits before / after | Leaves before / after |
|---|---:|---:|---:|---:|---:|---:|---:|
| uniform | 1M | 22.8 | 87.8 | 72.8 | -17% | 51 / 1 | 2,345 / 50 |
| log-uniform | 1M | 22.5 | 83.7 | 73.4 | -12% | 49 / 1 | 2,181 / 51 |
| zipf | 1M | 18.5 | 106.0 | 100.1 | -5% | 38 / 1 | 1,476 / 44 |
| clusters | 1M | 17.1 | 119.2 | 111.2 | -7% | 97 / 1 | 2,669 / 257 |
| sorted | 1M | 0.8 | 74.8 | 56.6 | -24% | 51 / 1 | 2,345 / 50 |
| uniform | 10M | 30.2 | 110.6 | 71.4 | -35% | 1,686 / 1 | 78,771 / 50 |
| log-uniform | 10M | 25.9 | 98.4 | 65.5 | -33% | 1,352 / 1 | 59,372 / 51 |
| zipf | 10M | 18.1 | 114.0 | 89.8 | -21% | 1,121 / 1 | 40,732 / 44 |
| clusters | 10M | 19.4 | 116.6 | 101.3 | -13% | 260 / 1 | 5,853 / 257 |
| sorted | 10M | 0.7 | 104.8 | 46.1 | -56% | 1,686 / 1 | 78,771 / 50 |

The parts, in the same order:

| Input | Keys | Count before / after | Scatter before / after | Leaves before / after | Count passes before / after |
|---|---:|---:|---:|---:|---:|
| uniform | 1M | 27.5 / 27.2 | 32.2 / 15.4 | 10.6 / 17.0 | 51 / 51 |
| log-uniform | 1M | 27.3 / 27.3 | 31.5 / 16.8 | 8.8 / 15.1 | 51 / 50 |
| zipf | 1M | 58.0 / 60.0 | 29.2 / 18.6 | 4.9 / 10.0 | 46 / 42 |
| clusters | 1M | 63.5 / 61.5 | 32.9 / 26.6 | 5.6 / 7.9 | 99 / 99 |
| sorted | 1M | 26.7 / 26.5 | 31.1 / 14.8 | 0.5 / 1.5 | 51 / 51 |
| uniform | 10M | 33.8 / 26.5 | 38.8 / 14.2 | 9.4 / 20.4 | 1,686 / 51 |
| log-uniform | 10M | 31.1 / 25.0 | 35.5 / 15.1 | 7.9 / 15.7 | 1,361 / 51 |
| zipf | 10M | 58.3 / 54.6 | 33.4 / 16.1 | 2.8 / 9.3 | 1,173 / 42 |
| clusters | 10M | 62.5 / 60.4 | 35.5 / 22.7 | 3.6 / 7.7 | 437 / 259 |
| sorted | 10M | 35.1 / 23.7 | 39.6 / 12.4 | 0.7 / 1.0 | 1,686 / 51 |

The scatter now runs once per key instead of twice. The count still runs about twice per key: once at the root, and once
in each child that is then refused. The leaves are larger, so their sort takes longer, but much less than the splits it
replaces.

## Consequence for P08

- A node whose score has one worker could be refused before its count, when no partition of its keys can pay. With the
  default coefficients and one worker, no split pays: a split of m keys into b bins saves at most m log2 b comparisons,
  and costs at least 2 m log2 b searches. The count of the children would then
  disappear, and the sort would come close to the variant with one level: 52.6 ns per key for 1,000,000 uniform keys.
  No task covers this yet.
- The zipf and cluster inputs need more counting passes, because of the fallback grids. Their count costs 55 to 62 ns
  per key.
- The coefficients of the score are still not calibrated.

## Method

- Program: `crates/ralps-bench/src/bin/scalar_profile.rs` of P08.1, compiled in release mode with Rust 1.98.0, without
  change. The code before is commit `de64331`, and the code after is the same commit with the P08.6 changes. Both
  programs ran one after the other, for each size.
- The raw files of both programs list the P08.6 changes in `changes_in_sort_code`, because each program reads the state
  of the repository when it runs. The program "before" was built from `de64331` without them.
- The inputs, repetitions and settings are those of P08.1.
- Rule fixed in advance: a run is kept only if other programs used less than 25% of the processors for every input, for
  both programs. Two runs on 1,000,000 keys were rejected. In the kept runs, other programs used 7.1% to 22.0% on
  1,000,000 keys and 3.5% to 13.8% on 10,000,000 keys.
- Machine: the laptop of P08.1.

Raw results for 1,000,000 keys, [before](../validation/p08-6-score-before-1m.jsonl) and
[after](../validation/p08-6-score-after-1m.jsonl), and for 10,000,000 keys,
[before](../validation/p08-6-score-before-10m.jsonl) and [after](../validation/p08-6-score-after-10m.jsonl).

## Limits

- The figures "before" are lower than in the [cell search report](16-cell-search.md), because this machine was much less
  busy. Only the runs of one report can be compared with each other.
- Branch and cache misses were not measured, because the system does not allow `perf`.
- Only u64 keys and one machine were tested. The frequency was not fixed. CUDA was not run.
