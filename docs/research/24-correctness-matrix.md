# Correctness matrix (P11.1)

## Result

Every sorter of the project gave the bits of `reference_sort` on every input of the matrix: 22,176 cells and no
failure. The run was on the development laptop, at commit `2119d06` with no change in the sorted code.

| Key | Cells | Failures |
|---|---:|---:|
| u32 | 3,696 | 0 |
| u64 | 3,696 | 0 |
| i32 | 3,696 | 0 |
| i64 | 3,696 | 0 |
| f32 | 3,696 | 0 |
| f64 | 3,696 | 0 |
| all | 22,176 | 0 |

Raw results, one line per cell with the SHA-256 of each input and of its reference output:
[p11-1-correctness-matrix.jsonl.gz](../validation/p11-1-correctness-matrix.jsonl.gz) (read it with `zcat`). Table:
[p11-1-correctness-matrix.md](../validation/p11-1-correctness-matrix.md). Checks and run:
[p11-1-correctness-checks.txt](../validation/p11-1-correctness-checks.txt).

## Matrix

- Keys: u32, u64, i32, i64, f32 and f64.
- Distributions: the eleven of BENCHMARKS.md, with each type's extremes: uniform, log-uniform, normal, lognormal,
  exponential, Pareto, Zipf, multimodal, duplicates, constant and clusters.
- Orders: generated, ascending (sorted) and descending (reverse).
- Sizes: 0, 1, 2, 3, 1,000, 10,000, 100,000 and 1,000,000 keys, seed 42.
- Sorters, each with two configurations:
  - the default grid of 256 intervals;
  - a grid of 16 intervals with smaller nodes, which uses the fallback grids more often.

  In each configuration:
  - the sequential recursion of `ralps-core`;
  - the parallel recursion of `ralps-cpu` with 1, 2, 4, 8 and 12 workers;
  - with the default grid only, on the Intel UHD Graphics: `device_sort`, and `hybrid_sort` with costs that send
    every block to the GPU and the parallel recursion as fallback. A block that falls back to the CPU fails its cell.
- Each input gets 14 cells, 1,584 inputs in all.

## Oracles

`run_cell` sorts a copy of the input and checks the output in two independent ways:
- `check_sorted` compares neighbouring keys in the total order. It also compares the sorted bit patterns of the input
  and the output, without calling the reference sort.
- The output must equal the bits of `reference_sort`, the unstable sort of the standard library with `total_order`.
  The first position that differs is recorded.

A sorter that returns an error or panics fails its cell, and the matrix goes on. The program exits with status 1 if
any cell fails.

## Checks of the checker

- `tests/correctness_matrix.rs`:
  - all six types, eleven distributions and three orders pass at 3,000 keys with the sequential and the parallel
    recursion;
  - wrong sorters are caught: an unsorted output, a lost key, -0.0 after 0.0, a changed NaN payload, an error, a panic
    (with its message);
  - the second oracle catches a wrong reference and a short one.
- 7 of 7 mutants of `correctness.rs` are killed.

```sh
cargo run --release --locked -p ralps-bench --features gpu --bin correctness_matrix -- OUTPUT.jsonl
```

Without the `gpu` feature, the GPU cells are recorded as not run.

## Limits

- Sizes stop at 1,000,000 keys. Larger sizes are P11.2, subject to memory.
- One machine: 12 logical processors and an integrated GPU. No CUDA, and no external baseline such as IPS4o or CUB.
- The GPU cells use the default grid only.
