# Measure the samplesort against the standard sorts (P14.3)

## Result

P14.3 times `samplesort` of `ralps-cpu` (P14.1) beside `std`, the sequential and parallel recursion of RALPS and
`par_sort_unstable_by` of Rayon. The benches show it as `samplesort-N`, with its own pool of 1, 2, 4, 8 or 12
workers. Both runs have the remedies on (`--remedies`: presortedness check, and the standard sort up to 100,000
keys). They ran at commit `4b5119b`, with no change to the sort code. `uncertainty` gives each `samplesort-N` cell
its speedup over `rayon-N`, with a 95 % interval and a verdict.

- **The samplesort does not beat Rayon on spread keys.** At 10,000,000 keys, 12 workers of the samplesort tie with
  12 workers of Rayon. The median speedup over the 13 inputs is 1.01 for u64 keys and 0.98 for f64 keys. On uniform
  keys it is 114.3 ms against 115.8 ms (u64) and 145.6 ms against 148.8 ms (f64), with the verdict "undecided". At
  1,000,000 keys it is slower, at a median of 0.84 (u64) and 0.88 (f64).
- **The prototype's gain is not reproduced.** The informal timing before P14.1 found 1.1 to 1.5 times the speed of
  Rayon on spread inputs, on a loaded machine. With intervals and a quiet machine, the best spread input is 1.11
  (u64 lognormal at 10,000,000 keys, "faster"), and most are "undecided".
- **Repeated keys are the weakness.** On duplicate keys at 10,000,000 keys, the samplesort is 0.33 (u64) and 0.38
  (f64) of Rayon, "slower": 86.1 ms against 28.5 ms. On clusters it is 0.52 and 0.61, and on u64 Pareto keys 0.65.
  `std` and Rayon sort few distinct values in near-linear time. The samplesort has no equality buckets, so it keeps
  splitting and sorting blocks of equal keys.
- **The wins over Rayon are constant, sorted and reverse keys.** The presortedness check of P13.1 makes these a
  single leaf: 1.19 to 1.79 times the speed of Rayon at 1,000,000 keys, and 1.04 to 2.64 times at 10,000,000 keys.
  The parallel recursion already won there (P13.6).
- **The samplesort is 1.5 to 2.2 times faster than the parallel recursion.** This is the median speedup of
  `samplesort-12` over `parallel-12` at 1,000,000 and 10,000,000 keys: 1.87 and 1.54 for u64 keys, and 2.17 and
  1.78 for f64 keys. It reaches 4.06 on f64 Pareto keys at 1,000,000 keys. On sorted and reverse keys, where both
  are one leaf, it is 0.87 to 0.99.
- **At 100,000 keys the samplesort is `std`.** The remedies send every block of at most 100,000 keys to the
  standard sort. This is the size that P13.2 measured for the union grid, not for the samplesort. At 100,000 keys,
  `samplesort-N` is therefore one sequential `std` call: 1.00 of `std` in median, and 0.29 to 0.56 of Rayon with 12
  workers on spread inputs. The samplesort has a lower threshold of its own (32,768 keys). With the remedies, it
  never runs a split at this size.
- **One worker of the samplesort is slower than `std`.** From 1,000,000 keys on, `samplesort-1` is 0.69 to 0.79 of
  `std` in median. Its sample, classification and scatter cost more than they save on one thread. Rayon with 1
  worker is also slower than `std` on spread inputs.

RALPS still has no performance advantage over a parallel standard sort. The claim "No performance superiority has
been established." of the README stands. The samplesort closes most of the gap of the parallel recursion: it is
about even with Rayon on spread keys at 10,000,000 keys, instead of 0.76 for the parallel recursion in P13.6. It
still loses on repeated keys and on blocks of 1,000,000 keys.

## Verdicts of the raw timings

The raw timings cover 26 inputs (13 distributions, u64 and f64) at 100,000, 1,000,000 and 10,000,000 keys. The f64
log-uniform input at 1,000,000 keys has no timing; see Load. The verdicts are those of the speedup of
`samplesort-12` over `rayon-12` ([uncertainty](../validation/p14-3-uncertainty.md)).

| Keys | Key | Faster | Slower | Undecided | Median speedup | Range |
|---:|---|---:|---:|---:|---:|---|
| 100,000 | u64 | 3 | 8 | 2 | 0.56 | 0.44 to 2.10 |
| 100,000 | f64 | 4 | 9 | 0 | 0.32 | 0.29 to 1.56 |
| 1,000,000 | u64 | 3 | 5 | 5 | 0.84 | 0.70 to 1.34 |
| 1,000,000 | f64 | 3 | 4 | 5 | 0.88 | 0.80 to 1.79 |
| 10,000,000 | u64 | 3 | 3 | 7 | 1.01 | 0.33 to 1.63 |
| 10,000,000 | f64 | 3 | 2 | 8 | 0.98 | 0.38 to 2.64 |

Across all sizes and key types, `samplesort-12` is "faster" than `rayon-12` on 19 cells, "slower" on 31 and
"undecided" on 27. For `parallel-12` over `rayon-12`, the same counts are 15, 56 and 6.

The medians at 12 workers, on uniform and duplicate keys:

| Keys | Input | `std` ms | `rayon-12` ms | `parallel-12` ms | `samplesort-12` ms |
|---:|---|---:|---:|---:|---:|
| 1,000,000 | u64 uniform | 20.7 | 6.7 | 14.0 | 7.9 |
| 1,000,000 | u64 duplicates | 3.7 | 5.4 | 17.2 | 7.0 |
| 10,000,000 | u64 uniform | 284.3 | 115.8 | 175.7 | 114.3 |
| 10,000,000 | u64 duplicates | 41.1 | 28.5 | 140.5 | 86.1 |
| 10,000,000 | f64 uniform | 452.5 | 148.8 | 259.1 | 145.6 |
| 10,000,000 | f64 duplicates | 51.3 | 35.9 | 177.0 | 94.1 |

From 1 to 12 workers, the samplesort gains 2.91 times on u64 uniform keys at 10,000,000 keys, and Rayon 3.32
times.

Raw files: [raw timings](../validation/p14-3-raw.jsonl), [uncertainty](../validation/p14-3-uncertainty.jsonl),
[scaling matrix](../validation/p14-3-scaling.jsonl) ([table](../validation/p14-3-scaling.md)).

## Scaling matrix

The scaling matrix covers 13 u64 inputs from 1,000 to 10,000,000 keys, with the median of 10 repetitions per cell.
It agrees with the raw timings. The median speedup of `samplesort-12` over `rayon-12` is:

| Keys | Inputs | Median | Range | Over `parallel-12` | Over `std` |
|---:|---:|---:|---|---:|---:|
| 1,000 | 13 | 2.89 | 1.68 to 21.72 | 0.98 | 1.00 |
| 10,000 | 13 | 1.21 | 0.62 to 3.74 | 0.99 | 1.00 |
| 100,000 | 13 | 0.55 | 0.40 to 2.22 | 1.00 | 1.01 |
| 1,000,000 | 8 | 0.87 | 0.73 to 1.52 | 2.24 | 1.60 |
| 10,000,000 | 13 | 0.99 | 0.31 to 1.74 | 1.43 | 1.67 |

Up to 100,000 keys, every RALPS sorter is `std`. Rayon's pool of 12 workers costs more than it saves below
10,000 keys.

## Load

Other programs ran during the measurement, among them another agent session. Each input records
`other_programs_percent`: the part of the machine that other programs used while it was measured. With
`--max-other-load 20` (commit `4b5119b`), an input above 20 % was measured again, up to 10 times. Each discarded
attempt is a `discarded_attempt` line of the raw file, with its load.

- Raw timings: 29 attempts discarded. 1 input stayed above 20 % in all 10 attempts and has no timing: f64 log-uniform
  at 1,000,000 keys (20.6 % in the last one). The kept inputs saw 11.3 % in median, and 20.0 % at most.
- Scaling matrix: 73 attempts discarded. 5 inputs at 1,000,000 keys have no timing (log-uniform, normal,
  lognormal, clusters and sorted, at 25.2 % to 49.2 % in their last attempt).

Before this option, the runner script redid the whole series whenever anything disturbed it. 282 series were
discarded that way, most after a few seconds; their logs are not in the repository. One run at a load of 10 % to
46 % finished 26 inputs and was set aside; it is not used.

At `4b5119b`, a failed measurement above the limit was discarded like a noisy one, and its error was not recorded
(Codex review of PR #101). Since `2b0ca90`, a failed measurement is kept and reported whatever the load. The sorters
are deterministic and have no `unsafe` code, so a wrong output would repeat in every attempt. Every discarded
attempt belongs to an input that has a kept attempt with valid outputs, except the 6 disturbed inputs, all at
1,000,000 keys. A run of `raw_timings --rayon --samplesort --remedies` at 1,000,000 keys at `2b0ca90`, outside the
repository and without a load limit, checked all 26 inputs of that size: 4,420 repetition lines, 0 failed
measurements ([checks](../validation/p14-3-samplesort-timing-checks.txt)).

The load of an input is computed from processor ticks of 10 ms. On inputs that take a few milliseconds it jumps
between values such as 0 % and 50 %.

```sh
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --features gpu --bin raw_timings -- \
  --max-other-load 20 --rayon --samplesort --remedies docs/validation/p14-3-raw.jsonl 100000 1000000 10000000
cargo run --release --locked -p ralps-bench --bin uncertainty -- \
  docs/validation/p14-3-raw.jsonl docs/validation/p14-3-uncertainty.jsonl
MALLOC_ARENA_MAX=1 cargo run --release --locked -p ralps-bench --bin scaling_matrix -- \
  --max-other-load 20 --rayon --samplesort --remedies docs/validation/p14-3-scaling.jsonl \
  1000 10000 100000 1000000 10000000
```

## Checks

- `crates/ralps-bench/tests/samplesort_timing.rs`: `Sorter::Samplesort` gives the bits of `reference_sort` on
  spread keys, hard floats, constant, reverse, small and empty blocks. It records at least one split and more than
  one leaf above 32,768 keys, and one leaf without a split below. `--samplesort` puts it after the earlier sorters,
  with the same numbers of workers.
- `crates/ralps-bench/tests/uncertainty.rs`: each `samplesort-N` gets its speedup over `rayon-N`, and a samplesort
  without a Rayon of its size gets none.
- `crates/ralps-bench/tests/load_retry.rs`: the parsing of `--max-other-load`, the detection of a load above the
  limit, and a run of `scaling_matrix` under a limit, where every input ends measured, not run or disturbed. A
  first version of this test assumed that a limit of 99.9 % is never reached; a load counted in ticks of 10 ms can
  read 100 % on an input of 1,000 keys, and the test failed once in the CI of PR #102.
- `load_retry.rs` also checks that a failed measurement is kept whatever the load.
- Mutation testing: 10 of 10 mutants killed, and the mutant that retries a failed measurement is killed too ([checks](../validation/p14-3-samplesort-timing-checks.txt)).

## Limits

- One laptop (Intel Core i7-10850H, 6 cores, 12 logical processors). Another agent session ran throughout, and 6
  inputs of the raw timings or the scaling matrix have no timing because of it.
- The threshold of 100,000 keys was measured for the union grid. A threshold measured for the samplesort would
  change the results at 100,000 keys, and perhaps at 1,000,000 keys.
- No equality buckets: repeated keys are 2 to 3 times slower than Rayon at 10,000,000 keys.
- Only u64 and f64 keys, and only sizes up to 10,000,000 keys. The memory guard allows no larger size on this
  machine.
- The retry path of `--max-other-load` was checked by hand, with a limit of 0 %, and not by a test. No test can
  load the machine on purpose.
