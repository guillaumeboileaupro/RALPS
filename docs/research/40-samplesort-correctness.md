# Check the samplesort on the correctness matrix (P14.2)

## Result

With `--samplesort`, `correctness_matrix` also runs `samplesort` of `ralps-cpu` on each pool of each
configuration. At commit `90b63ee`, with no change to the sort code, all 38,016 cells pass, and none fails. The run
covers 6 key types, 11 distributions, 3 orders, 8 sizes from 0 to 1,000,000 keys, 2 configurations, and the
integrated Intel UHD GPU. 15,840 of these cells are samplesort cells, `samplesort-1` to `samplesort-12`, and all
15,840 pass both oracles: `check_sorted` and the bits of `reference_sort`. The other 22,176 cells are those of
P11.1 ([correctness matrix](24-correctness-matrix.md)), and they still pass.

| Key | Cells | Failures |
|---|---:|---:|
| u32 | 6,336 | 0 |
| u64 | 6,336 | 0 |
| i32 | 6,336 | 0 |
| i64 | 6,336 | 0 |
| f32 | 6,336 | 0 |
| f64 | 6,336 | 0 |
| all | 38,016 | 0 |

The samplesort sorts a block of at most 32,768 keys by `reference_sort` without a split. In this matrix, its
splits can therefore run only at 100,000 and 1,000,000 keys: 3,960 of the samplesort cells. The other cells check that
small blocks fall back to `reference_sort`.

Raw file: [p14-2-correctness-matrix.jsonl.gz](../validation/p14-2-correctness-matrix.jsonl.gz)
([table](../validation/p14-2-correctness-matrix.md)).

## The cells

- The samplesort reads the settings of its configuration. "default" has the default grid and depth. "grid-16" has a
  depth bound of 16 and chunks of 4,096 keys for the presortedness check. Neither configuration turns on the
  remedies of P13. The matrix therefore checks the split on sorted, reverse and constant inputs as well.
- `crates/ralps-bench/tests/samplesort_matrix.rs` runs the samplesort with 3 workers on every key type,
  distribution and order at 66,313 keys, both without the remedies and with the presortedness check and a standard
  threshold of 1,000 keys, and checks both oracles. Without the remedies, at least 24 cells of each key type are
  split. A second test runs the program with `--samplesort` and checks that each configuration has one samplesort
  cell per recursion cell, and that all cells are valid.
- Mutation testing: 5 of 5 mutants killed ([checks](../validation/p14-2-samplesort-checks.txt)).

```sh
cargo run --release --locked -p ralps-bench --features gpu --bin correctness_matrix -- \
  --samplesort docs/validation/p14-2-correctness-matrix.jsonl && gzip -9 docs/validation/p14-2-correctness-matrix.jsonl
cargo test --locked -p ralps-bench --test samplesort_matrix
```

## Limits

- The matrix does not record which samplesort cells were split. Only the test counts the splits, at its own size.
- Above 1,000,000 keys and at depths beyond one split, the correctness comes from the tests of P14.1, not from the
  matrix.
- The run did not turn the remedies on in the samplesort cells; the test checks them at one size.
