# Matched ablations (P11.3)

## Result

The union grid is not the best grid of these ablations. With the same recursion and about the same number of cells,
sampled splitters are fastest on 8 of 13 u64 inputs and 6 of 13 f64 inputs, and never more than 1.26 times slower
than the fastest grid. The union grid is fastest on 1 and 2 inputs. In its worst case it is 1.74 times slower on u64
(lognormal) and 1.37 times slower on f64 (Pareto). Linear splitting with local bounds and the prefix grid lose up to
3.6 times on log-uniform and Pareto keys, where the union grid keeps its geometric half. The full recursion of RALPS,
with its score, coalescing and fallback grids, is 1.29 to 1.36 times slower than the fixed union grid in the median,
on one thread. This is a negative result for the claim that the union grid is the better split.

Where sampled splitters lose, they lose on repeated keys. They merge equal boundaries, so on duplicates they keep 2
of 512 cells and leave a leaf of 666,823 keys, and on clusters a leaf of 333,767. The standard sort handles these
leaves fast, so the time stays close. The largest leaf of the union grid on these inputs has 7,208 keys (Zipf).

The run was on the development laptop, at commit `56aaf43` with no change in the sorted code.

Each grid against the fastest grid of the same input (time / fastest time), over the 13 inputs:

| Key | Grid | Fastest on | Median | Worst | Worst input |
|---|---|---:|---:|---:|---|
| u64 | union | 1 | 1.08 | 1.74 | lognormal |
| u64 | linear | 2 | 1.41 | 2.97 | pareto |
| u64 | geometric | 0 | 1.23 | 1.98 | reverse |
| u64 | sampled-splitters | 8 | 1.00 | 1.26 | clusters |
| u64 | prefix | 2 | 1.50 | 2.95 | pareto |
| u64 | ralps / union | | 1.36 | 1.88 | clusters |
| f64 | union | 2 | 1.12 | 1.37 | pareto |
| f64 | linear | 3 | 1.25 | 3.63 | log-uniform |
| f64 | geometric | 1 | 1.25 | 1.78 | sorted |
| f64 | sampled-splitters | 6 | 1.00 | 1.17 | clusters |
| f64 | prefix | 1 | 1.24 | 1.76 | sorted |
| f64 | ralps / union | | 1.29 | 1.67 | zipf |

u64, 1,000,000 keys, median ms of 10 repetitions; the fastest grid in bold:

| Input | std | ralps | union | linear | geometric | sampled-splitters | prefix |
|---|---:|---:|---:|---:|---:|---:|---:|
| uniform | 19.8 | 65.4 | 45.4 | **44.7** | 72.5 | 46.4 | 45.2 |
| log-uniform | 19.9 | 65.3 | 48.8 | 113.3 | 45.4 | **45.0** | 112.9 |
| normal | 19.6 | 64.0 | 70.3 | 75.2 | 73.6 | **45.4** | 70.3 |
| lognormal | 18.3 | 62.5 | 71.3 | 97.2 | 66.3 | **41.1** | 93.3 |
| exponential | 20.0 | 63.3 | 70.9 | 71.5 | 71.6 | **44.3** | 71.9 |
| pareto | 4.5 | 51.5 | 38.1 | 87.7 | 33.8 | **29.5** | 87.1 |
| zipf | 13.7 | 88.5 | 48.0 | 84.2 | 45.6 | **45.5** | 79.6 |
| multimodal | 12.7 | 100.1 | 73.7 | 81.3 | 67.0 | **60.6** | 90.6 |
| duplicates | 3.2 | 65.6 | 42.4 | 42.0 | 40.2 | **33.4** | 42.5 |
| constant | 0.7 | 3.0 | 4.1 | **4.0** | 4.1 | 4.2 | 4.1 |
| clusters | 8.8 | 86.1 | **45.7** | 64.5 | 56.2 | 57.8 | 64.1 |
| sorted | 0.6 | 49.8 | 33.0 | 32.6 | 61.8 | 36.1 | **32.4** |
| reverse | 1.6 | 49.9 | 32.6 | 34.2 | 64.3 | 37.6 | **32.5** |

f64, 1,000,000 keys, median ms of 10 repetitions; the fastest grid in bold:

| Input | std | ralps | union | linear | geometric | sampled-splitters | prefix |
|---|---:|---:|---:|---:|---:|---:|---:|
| uniform | 35.6 | 109.9 | 85.5 | **85.3** | 110.4 | 86.1 | 113.7 |
| log-uniform | 37.7 | 102.1 | 80.9 | 265.1 | 75.4 | 78.0 | **73.0** |
| normal | 36.8 | 106.3 | 97.5 | **84.7** | 108.3 | 90.8 | 103.7 |
| lognormal | 36.5 | 98.0 | 104.5 | 128.1 | 98.7 | **79.0** | 97.8 |
| exponential | 38.6 | 103.5 | 109.3 | 109.5 | 103.6 | **85.8** | 97.9 |
| pareto | 38.9 | 116.6 | 96.0 | 135.8 | 99.7 | **69.9** | 101.0 |
| zipf | 24.3 | 124.6 | 74.6 | 113.3 | **66.8** | 67.0 | 86.7 |
| multimodal | 37.2 | 142.5 | 110.3 | 125.1 | 118.9 | **89.0** | 117.1 |
| duplicates | 3.8 | 81.2 | 56.9 | 58.3 | 49.9 | **47.0** | 48.4 |
| constant | 1.2 | 4.8 | **5.6** | 5.6 | 5.9 | 5.8 | 5.6 |
| clusters | 14.8 | 106.4 | **64.5** | 80.5 | 71.8 | 75.7 | 69.7 |
| sorted | 1.2 | 69.7 | 50.3 | **46.2** | 82.4 | 47.7 | 81.2 |
| reverse | 2.1 | 70.3 | 51.2 | 49.5 | 85.3 | **48.4** | 81.0 |

Raw results, one line per input and sorter with the manifest, the recursion and the 10 measured times:
[p11-3-ablation-matrix.jsonl](../validation/p11-3-ablation-matrix.jsonl). Table of every cell with splits, depth,
largest leaf and cells: [p11-3-ablation-matrix.md](../validation/p11-3-ablation-matrix.md). Checks and run:
[p11-3-ablation-checks.txt](../validation/p11-3-ablation-checks.txt).

## Matched recursion

`ablation_sort` is one recursion for every grid, so only the grid changes:
- at each node, the local bounds;
- the leaf rules of the core (`check_node`): at most one key, constant keys, at most 4,096 keys, depth 8;
- one grid, counted exactly;
- a scatter by cell into a scratch array and a copy back;
- recursion into each cell;
- a leaf sort with `reference_sort`.

A grid that puts every key in one cell makes the node a stalled leaf. There is no score, no coalescing and no
fallback.

The grids, with B = 256 intervals:
- union: the union of the linear and geometric grids of B intervals, at most 2B - 1 = 511 cells per region;
- linear: recursive linear splitting with local bounds, 2B - 1 intervals per region;
- geometric: the geometric grid alone, 2B - 1 intervals per region;
- sampled splitters: the quantiles of an evenly spaced sample of 16 keys per bin, as many bins as the union grid of
  the node has cells;
- prefix: the leading digit of the ordered encoding, the fewest bits whose values cover the cells of the union grid.
  On f64 keys this is the floating-point prefix grid of Lemma 11.

Each split records its cells and those of the union grid of the same node:
- linear, geometric and prefix have 0.87 to 1.18 times the cells of the union grid on u64, and linear and
  geometric exactly as many on f64;
- prefix on f64 has 0.25 to 0.98 times, because a digit that spans the sign and exponent bits has fewer values
  between the bounds;
- sampled splitters merge repeated boundaries and keep 0.004 to 1.00 times.

The match is therefore exact for the union grid and approximate for the others. The raw results give the cells of
every run.

Sorters timed beside the grids: `std`, and the sequential recursion of RALPS (`sort_block`) with the settings of
[worker scaling](14-worker-scaling.md). Protocol: 3 warmups, 10 measured repetitions, a random order of the sorters in
each round, the input copied outside the timed region and each output checked against the bits of the reference
sort.

## Verification

`tests/ablation_matrix.rs` checks:
- every grid on 11 distributions, 3 orders, 5 sizes and 3 key types, and on NaNs, signed zeros, infinities and
  subnormals, against the reference output;
- the cells of each grid against those of the union grid;
- the leaf rules;
- a stalled node of sampled splitters;
- the exact number of moved keys;
- the prefix width at powers of two;
- the deeper linear recursion on log-uniform keys;
- the configuration error when the node threshold is below 2B - 1;
- that every sorter gets the unsorted input in every round.

It kills 17 of 19 mutants; the two survivors are guards that no correct sorter reaches
([checks](../validation/p11-3-ablation-checks.txt)).

## Reading the results

- At 1,000,000 keys and B = 256, most grids split the root once and give leaves of a few thousand keys. The time is
  then mostly the leaf sorts and the cost of finding the cell of a key. Sampled splitters give leaves of almost equal
  size, which the leaf sort handles best. The union grid gives cells of unequal mass on uniform keys, because half of
  its boundaries are geometric.
- The geometric grid goes deeper on uniform and sorted keys (70 splits and depth 2 on uniform u64, against 1 split
  for the others) and loses up to 1.98 times.
- Linear and prefix grids put most log-uniform and Pareto keys in their first cells. They recurse to depth 3 and
  leave a leaf of 380,789 Pareto keys.
- RALPS on one thread pays for the candidates it profiles and for settings meant for 12 workers. This ablation does
  not measure its parallel benefit.

## Not ablated

- Scheduling: the [scaling matrix](25-scaling-matrix.md) compares 1 to 12 workers.
- Routing: the [crossover](23-gpu-crossover.md) compares the GPU and the CPU on the measured costs.
- SIMD: the project has no SIMD kernel to switch off.

## Limits

- One size (1,000,000 keys), one thread, B = 256, u64 and f64 keys, one machine and one run. Other programs used
  12 % of the processors in the median input, 26 % at most.
- The cells are matched per node, not per input: grids that recurse more have more cells in all.
- The ablation recursion has its own scatter. It is not the scatter of the core, so absolute times are not those of
  RALPS.
- No confidence intervals (P11.5).

## Run again

```sh
cargo run --release --locked -p ralps-bench --bin ablation_matrix -- OUTPUT.jsonl > OUTPUT.md
```

The output file must not exist. Sizes can be given after it.
