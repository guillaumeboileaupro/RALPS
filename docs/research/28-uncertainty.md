# Uncertainty of the timings (P11.5)

## Result

`uncertainty` reads the 1,820 repetition lines of the [raw timings](27-raw-timings.md) again. It groups them into
182 cells (key type, input, sorter) and finds no problem. For each cell it gives:
- the median and the quartiles;
- a 95 % interval of the median;
- for every sorter other than `std`, the speedup over `std` on the same input, with a 95 % interval and a verdict:
  - faster, when the whole interval is above 1;
  - slower, when the whole interval is below 1;
  - undecided, when the interval contains 1.

Verdicts of 13 inputs of 1,000,000 keys, at commit `e9fec2d` of the raw timings (faster / slower / undecided):

| Key | sequential | parallel-1 | parallel-2 | parallel-4 | parallel-8 | parallel-12 |
|---|---:|---:|---:|---:|---:|---:|
| u64 | 0 / 13 / 0 | 0 / 13 / 0 | 0 / 12 / 1 | 0 / 7 / 6 | 4 / 6 / 3 | 5 / 6 / 2 |
| f64 | 0 / 13 / 0 | 0 / 13 / 0 | 0 / 13 / 0 | 4 / 7 / 2 | 6 / 5 / 2 | 6 / 5 / 2 |

With 12 workers, the recursion is faster than `std` on these inputs:
- u64: uniform, log-uniform, normal, lognormal and exponential, with speedups of 1.38 to 1.70 and lower bounds of 1.12
  to 1.36;
- f64: the same five and multimodal, with speedups of 1.21 to 2.14 and lower bounds of 1.10 to 1.88.

It is slower on:
- sorted, reverse and duplicate keys, with speedups of 0.06 to 0.20 and upper bounds of at most 0.31;
- clusters for both key types, Pareto and multimodal u64, and constant f64.

Zipf, constant u64 and Pareto f64 stay undecided. The counts by medians in the raw timings note (5 of 13 and 6 of
13) are therefore not due to noise within the run. On one thread, the recursion is slower than `std` on all
13 inputs of both key types.

Relative to the median, the half width of the interval of the median has:
- a median of 11 % over all cells;
- a median of 18 % for `std`, 12 % for parallel-12 and 5 % for the sequential recursion;
- a largest value of 219 %, for `std` on constant u64 keys: median 0.76 ms, interval 0.67 to 4.02 ms.

Short times have the widest intervals.

The intervals do not cover the drift between runs. At the same size, 91 u64 cells also exist in the
[scaling matrix](25-scaling-matrix.md), which ran a day earlier on the same machine. For 45 of them, the earlier median
lies inside the interval of this run. The other 46 earlier medians all lie below it: the earlier run was faster. An
interval from one run therefore says how precisely the run measured its own median, not what another run would give.
A difference between two sorters is safer when both come from the same run, as the speedups here do.

Results: [p11-5-uncertainty.jsonl](../validation/p11-5-uncertainty.jsonl), one line per cell. Program output:
[p11-5-uncertainty-check.txt](../validation/p11-5-uncertainty-check.txt). Checks, oracle and commands:
[p11-5-uncertainty-checks.txt](../validation/p11-5-uncertainty-checks.txt).

## Method

- **Median.** The interval runs from the k-th smallest to the k-th largest of the n times. k is the largest rank
  whose coverage 1 - 2 P(B < k), with B binomial (n, 1/2), is at least 95 %. This assumes independent repetitions,
  but no shape of their distribution. For 10 repetitions k = 2: the second and ninth times, with coverage 97.85 %.
  Fewer than 6 repetitions cannot reach 95 %, and the program refuses them.
- **Speedup.** The speedup is median(`std`) / median(sorter) on the same input. Its interval is a percentile
  bootstrap: 10,000 resamples of both samples with replacement, from SplitMix64 with seed 42, then the 2.5 % and
  97.5 % quantiles of the resampled ratios. A file always gives the same intervals. A time of zero for the sorter is
  refused, because a resampled ratio would be infinite.
- **Checks.** The program fails when:
  - a line is not a JSON object, or a repetition line (a line with a `repetition` key) cannot be read;
  - an output was invalid;
  - the header declares no number of repetitions, or the repetitions of a cell are not 0 to that number - 1,
    exactly once each;
  - an input lacks a sorter that another input has, or a cell has no `std` baseline;
  - an interval cannot be computed;
  - the file has no repetition.

  It never replaces an existing output.

## Verification

`tests/uncertainty.rs` checks:
- the median ranks against exact integer binomial sums, from 6 to 120 values and at several levels, and with 2,000
  values, where 2^-n underflows;
- the refusals: empty samples, 1 and 5 values, wrong levels, a zero time, no resample;
- bootstrap percentiles on a sample whose resampled ratios are known exactly;
- that every value can be drawn;
- that the result depends only on the seed;
- the verdict at a ratio of exactly 1;
- the reading of raw lines, including broken lines: wrong types, escapes, repeated or missing fields, trailing text;
- the program on good and broken files, including a cell that lost its last repetition, spaces around a colon and a
  missing sorter.

The tests kill 35 of 35 mutants. Codex found the last two cases in the review of PR #83: before the fix, a cell
with 9 of its 10 repetitions was accepted, and repetition lines with a space before the colon were skipped.

An independent script recomputed the file with scipy and numpy:
- the median, the quartiles, the ranks and the coverages are equal in all 182 cells;
- an independent bootstrap of 20,000 resamples gives the same verdict in 156 of 156 comparisons;
- its endpoints are within 3 % in 154 comparisons and within 6.8 % in all of them. With 10 times, a resampled median
  takes few values, so the quantiles jump between them.

## Limits

- One machine and one size, and the input is the run of P11.4.
- Each round of an input runs every sorter once, in a random order. All the rounds of an input take a few seconds,
  though, so a slow period of the machine during that time is shared by all its repetitions. The intervals are then
  too narrow for another run. The bootstrap also resamples `std` and the sorter independently, and ignores that
  they shared rounds.
- The interval of a ratio of medians from 10 times is coarse. The percentile bootstrap of a median is known to
  undercover with small samples. No BCa or studentized interval was tried.
- No correction for multiple comparisons: 156 verdicts at 95 % leave several wrong verdicts to be expected.
- No interval between runs: that would need several runs of the same commit.

## Run again

```sh
cargo run --release --locked -p ralps-bench --bin uncertainty -- docs/validation/p11-4-raw-timings.jsonl OUTPUT.jsonl
```

The output file must not exist.
