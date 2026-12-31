# Compare with a parallel standard sort (P13.6)

## Result

Every earlier win of RALPS was measured against `std`, the sequential standard sort of Rust. P13.6 adds a fair
baseline: `par_sort_unstable_by` of Rayon with `SortKey::total_order`, on its own pool of the same 1, 2, 4, 8 and 12
workers. The benches show it as `rayon-N`. Both runs below have the remedies on (`--remedies`, see
[remedies](37-remedies.md)) and are at one commit, `ad0d223`, with no change to the sort code.

- **Rayon beats RALPS on every spread or repeated input.** With 12 workers at 1,000,000 keys, RALPS reaches 0.19
  to 0.52 times the speed of Rayon with 12 workers on the 20 inputs that are neither constant, sorted nor reverse.
  The verdict is "slower" in all 20.
- **RALPS wins only on constant, sorted and reverse keys.** There, the presortedness check of P13.1 makes a block
  one leaf, and RALPS with 12 workers is 1.24 to 1.80 times faster than Rayon with 12 workers, at 1,000,000 keys.
  These 6 cells are the only "faster" ones at that size. Rayon itself is slower than `std` on these inputs (0.71 to
  0.94, and 1.23 on f64 reverse keys), because `std` runs in linear time on them.
- **At 10,000,000 keys only uniform keys ran.** RALPS with 12 workers takes 142.8 ms and Rayon 108.9 ms in the
  scaling matrix (0.76 of Rayon). In the raw timings, the speedup over Rayon is 0.73 for u64 keys and 0.58 for f64
  keys, both "slower". The other inputs of that size were not run (see Limits).
- **Most of the gap is sequential.** Rayon with 1 worker is 1.3 to 11 times faster than the sequential recursion of
  RALPS at 1,000,000 keys: 1.9 to 2.7 times on spread inputs, 1.3 to 1.7 times on constant, sorted and reverse keys,
  and 2.9 to 11 times on Zipf, Pareto, clusters, multimodal and duplicate keys.
  RALPS with 1 worker scales to 4.45 times itself with 12 workers on uniform keys at 10,000,000 keys, more than
  Rayon (3.16 times itself), but it starts from a much slower sequential sort.
- **Below 100,000 keys the comparison is with `std`.** The remedies make RALPS call `std` up to 100,000 keys. There,
  Rayon with 2 or more workers is faster than RALPS in 63 of 104 cells, and RALPS with 1 worker is faster than Rayon
  with 1 worker in 24 of 26 cells, because `std` is faster than one worker of Rayon.

With a parallel baseline, RALPS has no performance advantage on the inputs it was designed for. The claim "No
performance superiority has been established." of the README stands, now against a parallel sort as well. The
parallel samplesort of P14 is the next candidate.

## Verdicts of the raw timings

The raw timings cover 26 inputs (13 distributions, u64 and f64) at 100,000 and 1,000,000 keys, and the uniform
inputs at 10,000,000 keys. Each cell of `parallel-N` gets its speedup over `rayon-N`, with the 95 % interval of
`uncertainty` and a verdict ([uncertainty](../validation/p13-6-uncertainty.md)).

Verdicts of the speedup of `parallel-N` over `rayon-N`, by size:

| Keys | Sorter | Faster | Slower | Undecided |
|---:|---|---:|---:|---:|
| 100,000 | parallel-1 | 24 | 0 | 2 |
| 100,000 | parallel-2 | 8 | 12 | 6 |
| 100,000 | parallel-4 | 9 | 17 | 0 |
| 100,000 | parallel-8 | 9 | 17 | 0 |
| 100,000 | parallel-12 | 7 | 17 | 2 |
| 1,000,000 | parallel-1 | 0 | 25 | 1 |
| 1,000,000 | parallel-2 | 0 | 22 | 4 |
| 1,000,000 | parallel-4 | 5 | 20 | 1 |
| 1,000,000 | parallel-8 | 6 | 20 | 0 |
| 1,000,000 | parallel-12 | 6 | 20 | 0 |
| 10,000,000 | each of the five | 0 | 2 | 0 |

Speedup of 12 workers at 1,000,000 keys, over `std` and over Rayon with 12 workers:

| Input | u64, RALPS over `std` | u64, Rayon over `std` | u64, RALPS over Rayon | f64, RALPS over `std` | f64, Rayon over `std` | f64, RALPS over Rayon |
|---|---:|---:|---:|---:|---:|---:|
| uniform | 1.49 | 3.16 | 0.47 | 1.71 | 4.19 | 0.41 |
| log-uniform | 1.51 | 3.28 | 0.46 | 1.80 | 3.95 | 0.45 |
| normal | 1.54 | 3.20 | 0.48 | 1.76 | 4.25 | 0.41 |
| lognormal | 1.36 | 3.25 | 0.42 | 1.97 | 4.04 | 0.49 |
| exponential | 1.50 | 3.09 | 0.49 | 1.85 | 4.24 | 0.44 |
| pareto | 0.35 | 0.68 | 0.52 | 0.83 | 4.43 | 0.19 |
| zipf | 0.74 | 2.89 | 0.26 | 0.89 | 3.12 | 0.28 |
| multimodal | 0.66 | 2.78 | 0.24 | 1.21 | 3.99 | 0.30 |
| duplicates | 0.21 | 0.57 | 0.36 | 0.21 | 0.59 | 0.35 |
| constant | 0.92 | 0.71 | 1.30 | 1.69 | 0.94 | 1.80 |
| clusters | 0.47 | 1.35 | 0.35 | 0.64 | 1.83 | 0.35 |
| sorted | 0.88 | 0.71 | 1.24 | 1.58 | 0.94 | 1.69 |
| reverse | 1.00 | 0.79 | 1.27 | 1.79 | 1.23 | 1.45 |

The ratios come from the medians of [p13-6-uncertainty.jsonl](../validation/p13-6-uncertainty.jsonl).

## Scaling matrix

The scaling matrix adds the column "Speedup over Rayon": `parallel-N` against `rayon-N` of the same input and size.
Rayon rows give their "over 1 worker" against `rayon-1`
([scaling matrix](../validation/p13-6-scaling.md), [raw](../validation/p13-6-scaling.jsonl)). At 10,000,000
uniform keys:

| Sorter | Median ms | Over `std` | Over 1 worker | Over Rayon |
|---|---:|---:|---:|---:|
| std | 239.0 | 1.00 | | |
| parallel-1 | 635.1 | 0.38 | 1.00 | 0.54 |
| parallel-12 | 142.8 | 1.67 | 4.45 | 0.76 |
| rayon-1 | 343.9 | 0.70 | 1.00 | |
| rayon-12 | 108.9 | 2.19 | 3.16 | |

## The baseline

- `Sorter::Rayon(workers)` in `crates/ralps-bench/src/scaling.rs` runs
  `pool.run(|| keys.par_sort_unstable_by(K::total_order))` on its own `CpuPool` of that many workers. It reports one
  leaf, the whole input.
- `total_order` is equal only for keys with equal bits, so the output is the output of `reference_sort` bit for
  bit, NaN payloads and signed zeros included. Every timed run checks it, as for the other sorters.
- `raw_timings --rayon` and `scaling_matrix --rayon` add `rayon-N` for each pool size after the recursions
  (`matrix_sorters` in `crates/ralps-bench/src/bin/common/mod.rs`). `uncertainty` adds `rayon_speedup`, its interval
  and `rayon_verdict` to each `parallel-N` cell that has a `rayon-N` cell of the same input.

## Checks

- `crates/ralps-bench/tests/rayon_baseline.rs`: the name of the sorter; the output equals the reference bit for bit
  on hard floats (NaN payloads, signed zeros, infinities, subnormals), constant, descending, empty and single keys;
  the order of `matrix_sorters`.
- `crates/ralps-bench/tests/uncertainty.rs`: each `parallel-N` cell is compared with `rayon-N` and the summary
  counts the verdicts.
- Mutation testing: 7 of 7 mutants killed ([checks](../validation/p13-6-rayon-checks.txt)).
- The raw timings checked 6,480 repetition lines, 0 problems, 0 failed measurements
  ([raw](../validation/p13-6-raw.jsonl), [summary](../validation/p13-6-raw.md)).

```sh
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --features gpu --bin raw_timings -- \
  --rayon --remedies docs/validation/p13-6-raw.jsonl 100000 1000000 10000000
cargo run --release --locked -p ralps-bench --bin uncertainty -- \
  docs/validation/p13-6-raw.jsonl docs/validation/p13-6-uncertainty.jsonl
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --bin scaling_matrix -- \
  --rayon --remedies docs/validation/p13-6-scaling.jsonl 1000 10000 100000 1000000 10000000
```

## Limits

- At 10,000,000 keys only the uniform inputs ran. The memory guard of the benches needs 3,861,225,472 bytes
  available for the other inputs, and the laptop had 3.73 to 3.75 GB available after the first one: 24 of 26 cells
  of the raw timings and 12 of 13 inputs of the scaling matrix are "not run". The table at 10,000,000 keys of
  [remedies](37-remedies.md) has no Rayon row.
- The other programs used at most 8.9 % of the machine during the raw timings and 9.5 % during the scaling matrix.
  One attempt of the raw timings was discarded because another session started during it.
- Rayon is one parallel sort. Other parallel sorts (a parallel samplesort, IPS4o, a parallel radix sort) were not
  measured.
- One laptop, one run, CPU governor `powersave`, thermal state not controlled.
