# Sampled splitters as a candidate grid (P13.3)

## Result

Negative. With `BlockSettings::sampled_splitters`, every node of the recursion also counts a grid of sampled
splitters, and the same score chooses between its partition and those of the union grid. On the matched ablation
of P11.3 (1,000,000 keys, one thread, 13 inputs of u64 and f64 keys), this made the recursion of RALPS **1.50 times
slower** in the median (0.74 to 1.82). It was faster only on multimodal keys: 0.80 times the time before on u64 and
0.74 on f64. The sorts stay correct: the correctness matrix passes on all 22,176 cells with the setting on.

The setting stays off by default. N1 of the [negative results](30-negative-results.md) is not remedied this way.

## Contract

- `sampled_splitters` (off by default): at a node that may be split, after the union grid is counted, the recursion
  takes an evenly spaced sample of `SAMPLE_KEYS_PER_CELL` (16) keys per cell of the union grid, builds a grid from
  its quantiles with as many bins as the union grid has cells, counts it exactly over the node, and adds its
  partition to the candidates. The fallback grids, when configured, come after it. `choose_split` picks among all
  partitions with the same score as before.
- The sample grid has the same number of cells as in the ablation of P11.3, so the candidate is the grid measured
  there.
- `max_cells` grows by one cell per region with the setting on, so the memory plan covers the sample grid, which
  has at most one cell per boundary and one more per region.
- The output has the bits of `reference_sort` whichever partition is chosen. A repeated quantile is removed by the
  grid, so repeated keys give fewer cells, not an error.
- There is no new error path: the counts and the scatter are those of the other candidates.

## Why it is slower

In this ablation the root is split once and its children are sorted as leaves, both before and after (26 of 26
inputs keep the same number of splits). Counting a node searches every key in the grid, and the count and the
scatter are most of the time of the recursion ([profile](15-scalar-profile.md)). The extra candidate adds one more
full count of the root: 8 to 63 ms more on 1,000,000 keys, while the recursion took 50 to 137 ms before. The
better partition, where it is chosen, does not repay that count except on multimodal keys.

The ablation also shows where the gain of sampled splitters comes from: used alone, as the only grid, they need
one count. With the setting on, the recursion of RALPS is a median 2.21 times slower than the sampled grid alone on
u64 keys and 1.93 times on f64. A remedy would have to replace the union count, not add to it; that is a change of
the method, not tested here.

## Measurement

All three runs are at commit 7e9dcf2 with a clean tree. The ablations use the default sizes (1,000,000 keys),
10 repetitions after 3 warmups and `MALLOC_ARENA_MAX=1`. Other programs used at most 20 % of the machine. The time
of `std`, which does not change, differs between the runs by 0.66 to 1.26 times (median 0.97 and 1.00), so a
single cell can move by that much; the 1.50 median is well outside it.

```sh
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --bin ablation_matrix -- \
  docs/validation/p13-3-ablation-before.jsonl
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --bin ablation_matrix -- \
  --sampled-splitters docs/validation/p13-3-ablation-after.jsonl
cargo run --release --locked -p ralps-bench --features gpu --bin correctness_matrix -- \
  --sampled-splitters docs/validation/p13-3-correctness-matrix.jsonl && gzip -9 docs/validation/p13-3-correctness-matrix.jsonl
```

Raw results: [ablation before](../validation/p13-3-ablation-before.jsonl)
([table](../validation/p13-3-ablation-before.md)), [ablation after](../validation/p13-3-ablation-after.jsonl)
([table](../validation/p13-3-ablation-after.md)) and
[correctness matrix](../validation/p13-3-correctness-matrix.jsonl.gz)
([table](../validation/p13-3-correctness-matrix.md)).

Median times of the recursion of RALPS, in ms:

| Key | Input | Before | After | After / before |
|---|---|---:|---:|---:|
| u64 | uniform | 61.71 | 102.51 | 1.66 |
| u64 | normal | 63.20 | 100.37 | 1.59 |
| u64 | multimodal | 94.50 | 75.19 | 0.80 |
| u64 | clusters | 80.28 | 107.44 | 1.34 |
| u64 | duplicates | 63.76 | 74.25 | 1.16 |
| u64 | constant | 3.15 | 3.01 | 0.96 |
| f64 | uniform | 102.66 | 165.82 | 1.62 |
| f64 | multimodal | 137.41 | 102.02 | 0.74 |
| f64 | pareto | 118.69 | 161.52 | 1.36 |
| f64 | duplicates | 79.16 | 87.23 | 1.10 |

Over the 13 inputs the ratio after / before has a median of 1.59 on u64 keys (0.80 to 1.82) and 1.45 on f64 keys
(0.74 to 1.62). Constant keys are never split, so their time does not change. The correctness matrix ran the
sequential and parallel recursions with 1, 2, 4, 8 and 12 workers, with the default grid and with the small grid
whose fallback grids are used more often, and `device_sort` and `hybrid_sort` on the Intel UHD: 0 failures in
22,176 cells.

## Verification

- `crates/ralps-core/tests/sampled_splitters.rs`: 6 tests compare the bits with `reference_sort`. On a cluster
  that the union grid cannot split, the sample grid gives leaves of less than one eighth of the block, where the
  union grid leaves one of 9,900 keys; on spread keys both settings give the same leaves; repeated keys (few values,
  and one value that holds most keys, where sampled splitters lost in P11.3), floats with NaN payloads and both
  zeros, the fallback grids together with the sample grid, and the bound of `max_cells`.
- `crates/ralps-cpu/tests/parallel_recursion.rs`: on pools of 1, 3 and 8 workers, with and without the fallback,
  the leaves and totals are those of the sequential sort.
- Mutation testing by hand: 6 of 7 mutants are killed. The survivor samples one key per cell instead of 16: a
  smaller sample still balances the test cluster, and the size of the sample changes the quality of the split, not
  its correctness. Output: [p13-3-sampled-checks.txt](../validation/p13-3-sampled-checks.txt).

## Limits

- One laptop, one run of each setting, one thread, and only 1,000,000 keys.
- Which partition the score chose at each node is not recorded; the gain on multimodal keys is the only sign that
  the sample grid was chosen.
- The score does not include the cost of counting a candidate, so it cannot weigh the extra count against the
  better partition.
- The parallel recursion was checked for correctness but not timed with the setting.
