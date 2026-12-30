# Detect presorted input (P13.1)

## Result

With `BlockSettings::detect_presorted`, a block whose keys are already in order is one leaf and is not split. On
10,000,000 sorted keys the sequential sort takes 16.5 ms instead of 480.5 ms, and 12 workers take 4.93 ms instead
of 118.3 ms. 12 workers are now faster than `std` on sorted and reverse keys at 10,000,000 keys, by 1.47 and 1.19
times. The other inputs do not change beyond the noise of the run. This is the remedy for N4 of the
[negative results](30-negative-results.md); the threshold below which RALPS would call `std` is P13.2.

The check is off by default. `scaling_matrix --detect-presorted` turns it on.

## Contract

- `key_order` reads the block once, comparing neighbors with `SortKey::total_order`. It returns whether the block is
  ascending and whether it is descending, and stops as soon as both are false. `order_reason` maps the pair to a leaf:
  ascending gives `Sorted`, descending only gives `Reversed`, otherwise no leaf. `presorted` combines the two.
- `presorted_leaf` checks the block only when `detect_presorted` is set, the block has more keys than
  `small_node_keys` and `max_depth` is not 0. Below those limits `check_node` decides as before, so a small,
  constant or depth-limited block keeps its reason. An ascending block whose first and last keys are equal is
  `Constant`.
- The sequential `sort_block` calls `presorted_leaf` before `Bounds::of`, so an ordered block costs one pass, not a
  pass for the bounds and one for the order.
- The parallel `sort_block` of `ralps-cpu` runs the check on the workers of the pool: `key_order_chunks` checks
  chunks of `chunk_keys` keys that overlap by one key, and the block is ordered when every chunk is.
- `Sorted` is not sorted again. `sort_single_leaf` reverses a `Reversed` leaf. Two keys tie under `total_order` only
  when their bits are equal, so the reversed block has the bits of `reference_sort`, including equal runs, +0 and -0,
  and NaN payloads.
- Only the root is checked. A block that is ordered except for one key is split as before.
- The check has no error path: it reads the keys and changes nothing until it returns a leaf.

## Three versions

The first version ([d421cc6](https://github.com/guillaumeboileaupro/RALPS/commit/d421cc6)) checked the order inside
`open_block`, after the bounds. On 10,000,000 sorted keys the sequential sort took 57.7 ms, against 11.2 ms for
`std` in that run: computing the bounds costs about 4 ns a key.

The second version ([d3d3c11](https://github.com/guillaumeboileaupro/RALPS/commit/d3d3c11)) checks before the bounds
and maps an ascending block with equal ends to `Constant`. It made constant keys slower with 12 workers, from 0.943
to 1.239 ms at 1,000,000 keys, because one thread checked the order where the pool had computed the bounds.

The third version ([49c1475](https://github.com/guillaumeboileaupro/RALPS/commit/49c1475)) checks the order on the
pool. It is the version measured below.

## Measurement

Both runs are at commit 49c1475 with a clean tree, 1,000,000 and 10,000,000 keys, 10 repetitions after 3 warmups,
and `MALLOC_ARENA_MAX=1`. Other programs used at most 16.1 % of the machine during the runs.

```sh
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --bin scaling_matrix -- \
  docs/validation/p13-1-presorted-before.jsonl 1000000 10000000
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --bin scaling_matrix -- \
  --detect-presorted docs/validation/p13-1-presorted-after.jsonl 1000000 10000000
```

Raw results: [before](../validation/p13-1-presorted-before.jsonl) ([table](../validation/p13-1-presorted-before.md))
and [after](../validation/p13-1-presorted-after.jsonl) ([table](../validation/p13-1-presorted-after.md)).

Median times in ms, and the speedup of each sorter over `std` in the same run:

| Input | Keys | Sorter | Before | After | Over `std`, before | Over `std`, after |
|---|---:|---|---:|---:|---:|---:|
| sorted | 1,000,000 | sequential | 54.138 | 1.672 | 0.012 | 0.416 |
| sorted | 1,000,000 | parallel-12 | 11.297 | 0.765 | 0.058 | 0.909 |
| reverse | 1,000,000 | sequential | 52.416 | 2.521 | 0.028 | 0.613 |
| reverse | 1,000,000 | parallel-12 | 10.961 | 1.599 | 0.132 | 0.966 |
| constant | 1,000,000 | sequential | 3.042 | 1.417 | 0.222 | 0.513 |
| constant | 1,000,000 | parallel-12 | 0.902 | 0.683 | 0.747 | 1.064 |
| sorted | 10,000,000 | sequential | 480.540 | 16.487 | 0.014 | 0.439 |
| sorted | 10,000,000 | parallel-12 | 118.254 | 4.931 | 0.059 | 1.469 |
| reverse | 10,000,000 | sequential | 485.840 | 28.797 | 0.041 | 0.693 |
| reverse | 10,000,000 | parallel-12 | 138.811 | 16.765 | 0.144 | 1.191 |
| constant | 10,000,000 | sequential | 31.849 | 14.231 | 0.250 | 0.519 |
| constant | 10,000,000 | parallel-12 | 5.971 | 5.013 | 1.331 | 1.474 |

On the ten other inputs the sequential and 12-worker times of the second run are 0.84 to 1.15 times those of the
first, and the times of `std`, which does not change, 0.80 to 1.26 times. Zipf at 10,000,000 keys is the exception:
`std` itself took 2.36 times longer in the second run, so that cell is noise of the machine, not an effect of the
check. On an unordered block `key_order` stops at the first pair of neighbors that rules out the second direction.

Constant keys are faster with the check because an ascending block with equal ends becomes a `Constant` leaf
before the bounds are computed.

## Verification

- `crates/ralps-core/tests/presorted_input.rs`: 9 tests compare the bits with `reference_sort`. They cover both
  directions, runs of equal keys, reversed floats with +0, -0 and NaN payloads, a block ordered but for one key,
  the check turned off, the reasons of `check_node` that come first, the limits of `presorted_leaf`, and
  `key_order`, `order_reason` and `presorted_leaf_by`.
- `crates/ralps-cpu/tests/parallel_recursion.rs`: an ordered block is one leaf on every pool, and
  `key_order_chunks` gives the order of the whole block when a descent falls on a chunk boundary, on a plateau and on
  a turn.
- Mutation testing by hand (no `cargo mutants` on this machine): 15 of 18 mutants are killed. The three that survive
  do not change the result: replacing the reversal by `reference_sort`, which gives the same bits; checking a block
  of up to `chunk_keys` keys in chunks; and a minimum chunk of 2 keys instead of 1. Output:
  [p13-1-presorted-checks.txt](../validation/p13-1-presorted-checks.txt).

## Limits

- One laptop and one run for each setting.
- The check is off by default in the benchmarks, so the earlier matrices and notes still describe the method without
  it.
- Only the root block is checked. A block that is nearly sorted, or made of a few sorted runs, is split as before.
- The sequential sort stays 2.3 times slower than `std` on sorted keys at 10,000,000 keys, and 12 workers stay
  slower than `std` on sorted and reverse keys at 1,000,000 keys.
