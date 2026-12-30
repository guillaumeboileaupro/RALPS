# Call the standard sort below a measured size (P13.2)

## Result

With `BlockSettings::standard_max_keys` set to 100,000, a block of at most 100,000 keys is sorted by the standard
sort. Up to that size every sorter of the project now ties with `std`: the median speedup over `std` of the
sequential sort and of 12 workers is 0.98 to 1.00, instead of 0.11 to 0.70. Above it nothing changes beyond the
noise of the run. This is the second remedy for N4 of the [negative results](30-negative-results.md); the first is
the [presortedness check](33-presorted-input.md).

The threshold is not a default. The settings keep 0 unless a caller sets it, and `scaling_matrix
--standard-max-keys N` sets it. The value measured on the development laptop is recorded as
`ralps_cpu::MEASURED_STANDARD_MAX_KEYS`, and `python3 experiments/standard_threshold.py --check` recomputes it from
the raw file.

## Contract

- `standard_leaf` gives `LeafReason::Standard` when the block has more than one key and at most
  `standard_max_keys` keys, and nothing otherwise. It reads only the length. 0 turns it off.
- Both `sort_block`, sequential and parallel, call it first: before the presortedness check, the bounds and the
  memory plan. The parallel one calls it before it enters the pool, so the block is sorted on the calling thread.
- A `Standard` leaf is sorted by `reference_sort`, so its output has the bits of `reference_sort`.
- A block of at most one key keeps `AtMostOneKey`. A block above the threshold is sorted as before, with the same
  leaves and totals.
- The threshold applies to the block given to `sort_block`, not to the nodes of the recursion, which keep
  `small_node_keys`.
- There is no error path: the check reads a length.

## How the threshold is measured

`scaling_matrix` without the threshold ran at 1,000, 10,000, 100,000, 200,000, 300,000, 500,000, 700,000 and
1,000,000 keys. For each size, `experiments/standard_threshold.py` counts the inputs on which the parallel sorter with
the most workers (12) has a median time below the one of `std`. The threshold is the largest measured size below the
first size with such a win: up to it no measured input is sorted faster by the recursion. The rule was fixed before
the run.

| Keys | Inputs won by 12 workers, of 13 |
|---:|---:|
| 1,000 | 0 |
| 10,000 | 0 |
| 100,000 | 0 |
| 200,000 | 1 |
| 300,000 | 0 |
| 500,000 | 5 |
| 700,000 | 5 |
| 1,000,000 | 5 |

The single win at 200,000 keys is exponential keys, 1.08 times faster than `std`; at 300,000 keys no input wins. At
100,000 keys the closest input is lognormal, at 0.99. The threshold is therefore 100,000 keys. A finer grid between
100,000 and 500,000 keys could move it; the rule keeps the safe side.

## Measurement

Both runs are at commit e56253d with a clean tree, 10 repetitions after 3 warmups, and `MALLOC_ARENA_MAX=1`. Other
programs were busy during the runs: in most cells they used less than 15 % of the machine, but up to 66.7 % in the
first run (reverse keys at 1,000) and up to 50 % in the second. The time of `std`, which does not change, differs
by up to 1.33 times between the runs, so only speedups over `std` within one run are compared.

```sh
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --bin scaling_matrix -- \
  docs/validation/p13-2-standard-before.jsonl 1000 10000 100000 200000 300000 500000 700000 1000000
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --bin scaling_matrix -- \
  --standard-max-keys 100000 docs/validation/p13-2-standard-after.jsonl 1000 10000 100000 200000 300000 500000 700000 1000000
```

Raw results: [before](../validation/p13-2-standard-before.jsonl) ([table](../validation/p13-2-standard-before.md))
and [after](../validation/p13-2-standard-after.jsonl) ([table](../validation/p13-2-standard-after.md)).

Speedup over `std` in the same run, over the 13 inputs: median, and lowest to highest.

| Keys | Sequential, before | Sequential, after | 12 workers, before | 12 workers, after |
|---:|---:|---:|---:|---:|
| 1,000 | 0.70 (0.18-0.79) | 1.00 (0.99-1.00) | 0.35 (0.05-0.79) | 1.00 (0.99-1.05) |
| 10,000 | 0.11 (0.01-0.30) | 1.00 (0.84-1.08) | 0.12 (0.01-0.42) | 1.00 (1.00-1.16) |
| 100,000 | 0.16 (0.02-0.50) | 0.98 (0.94-1.04) | 0.22 (0.03-0.99) | 0.98 (0.86-1.06) |
| 200,000 | 0.14 (0.02-0.45) | 0.13 (0.02-0.35) | 0.29 (0.04-1.08) | 0.29 (0.04-0.82) |
| 300,000 | 0.14 (0.01-0.25) | 0.14 (0.01-0.34) | 0.42 (0.03-0.85) | 0.41 (0.03-1.10) |
| 500,000 | 0.20 (0.01-0.30) | 0.19 (0.01-0.30) | 0.72 (0.05-1.30) | 0.76 (0.05-1.30) |
| 700,000 | 0.13 (0.01-0.29) | 0.16 (0.03-0.33) | 0.75 (0.06-1.39) | 0.66 (0.09-1.45) |
| 1,000,000 | 0.14 (0.01-0.31) | 0.15 (0.01-0.32) | 0.66 (0.06-1.43) | 0.60 (0.06-1.42) |

Up to 100,000 keys the sorters run the same code as `std` after one length check, so a speedup above 1 there is
noise, not a gain: the best the threshold can give is a tie. On 10,000 uniform keys, for instance, 12 workers took
0.510 ms against 0.212 ms for `std` before, and 0.137 ms against 0.138 ms after.

## Verification

- `crates/ralps-core/tests/standard_threshold.rs`: 5 tests compare the bits with `reference_sort`. They cover a
  block just below, at and above the threshold, the threshold turned off, blocks of zero and one key, the order of
  the checks (sorted, reversed, constant and small blocks below the threshold are `Standard`; above it the
  presortedness check decides), and floats with NaN payloads and both zeros.
- `crates/ralps-cpu/tests/parallel_recursion.rs`: on pools of 1, 3 and 8 workers, the leaves and totals are those
  of the sequential sort, and a block at the threshold is one `Standard` leaf.
- `experiments/test_standard_threshold.py`: 10 tests of the rule, the missing cells and the constant, including
  the committed raw file.
- Mutation testing by hand: 9 of 9 mutants of the new code are killed. Output:
  [p13-2-standard-checks.txt](../validation/p13-2-standard-checks.txt).

## Limits

- One laptop, one run for each setting, on a busy machine. Another machine needs its own measurement.
- The grid of sizes is coarse between 100,000 and 500,000 keys.
- The threshold is one number for every input and every number of workers, measured with 12 workers. The sequential
  sort never beats `std` in this run, so for it any threshold would only help.
- The threshold gives a tie, not a gain, and does not change any size above it.
