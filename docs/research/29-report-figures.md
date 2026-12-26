# Report figures (P12.1)

## Result

`experiments/report_figures.py` draws four figures from the raw results of P11 that are in the repository. It uses
only the Python standard library. Each figure is an SVG file with a CSV file of the plotted values, in
[figures](figures/).

[manifest.json](figures/manifest.json) records the SHA-256 of the three source files and of the eight outputs.
`python3 experiments/report_figures.py --check` draws the figures again and fails when:
- a source is missing or differs from the manifest;
- the raw data lack a cell that a figure needs;
- a written file is missing, unexpected or not reproduced byte for byte.

The tests of `experiments` run this check in CI, so a figure cannot drift from its data unnoticed.

## The figures

### Speedup by size

![Speedup of 12 workers over std by input size](figures/scaling-speedup.svg)

The source is the [scaling matrix](25-scaling-matrix.md) of 13 inputs of u64 keys, one run. The line is the median,
over the inputs, of the speedup of 12 workers over `std`, and the band runs from the slowest to the fastest input.
The median stays below 1 at every size. It is lowest at 10,000 keys (0.12), and reaches 0.73 at 1,000,000 keys and
0.92 at 10,000,000 keys. At 10,000,000 keys the fastest input is 1.71 times faster than `std`, and sorted keys are
13 times slower (0.08). Values: [scaling-speedup.csv](figures/scaling-speedup.csv).

### Speedups and their intervals

![Speedup of 12 workers over std with 95 % intervals](figures/uncertainty-parallel-12.svg)

The source is the [uncertainty](28-uncertainty.md) of the raw timings, 1,000,000 u64 and f64 keys. Each dot is a
speedup and each line its 95 % bootstrap interval. The five smooth distributions are faster than `std` with both key
types, and f64 keys gain more than u64 keys. Sorted, reverse and duplicate keys are 5 to 18 times slower. The intervals of
Zipf (both key types), Pareto f64 and constant u64 cross 1; that of constant u64 is the widest (0.69 to 2.86).
Values: [uncertainty-parallel-12.csv](figures/uncertainty-parallel-12.csv).

### Grid ablation

![Time of each variant over the fastest grid](figures/ablation-grids.svg)

The source is the [matched ablations](26-matched-ablations.md), 26 inputs of 1,000,000 keys, one thread. For each
input, every time is divided by the fastest of the five grids. Sampled splitters are fastest on 14 inputs and at
worst 1.26 times the fastest grid. The union grid of RALPS is fastest on 3, with a median of 1.11 and a worst case of
1.74. The full RALPS sort has a median of 1.52. `std` takes a third of the time of the fastest grid (median 0.33):
on one thread no grid comes close to it. Values: [ablation-grids.csv](figures/ablation-grids.csv).

### Drift between runs

![Median of the scaling matrix over the median of the raw timings](figures/run-drift.svg)

The sources are the scaling matrix and the uncertainty of the raw timings, which ran a day apart on the same laptop.
Each dot is one u64 cell of 1,000,000 keys: the median of the earlier run divided by the median of the later one. A
hollow dot lies outside the 95 % interval of the later run. 45 of the 91 cells lie inside. All 46 others lie below 1,
so the earlier run was faster, by up to 24 %. Values: [run-drift.csv](figures/run-drift.csv).

## Verification

`experiments/test_report_figures.py` has 11 tests:
- the committed figures are reproduced, and two generations give the same bytes;
- plotted values are compared with an independent reading of the raw files: a speedup and its interval, the summary
  at 10,000,000 keys, and the counts of the ablation note;
- a copy of the repository with a changed source, a missing source, an edited, missing or extra figure, or a
  missing manifest fails, with the expected problems;
- the rows of each figure are checked on small hand-made records, including a missing cell and a line that is not
  JSON.

The tests kill 16 of 16 mutants of the generator. They run in CI with the other tests of `experiments`.

Before the figures were committed, they were drawn as PNG files and inspected. That led to three corrections:
- the band of the first figure is an opaque light blue, because some renderers drew a transparent fill as solid;
- that figure gained a 0.02 tick;
- the labels of the ablation figure moved to a column of their own, where they no longer overflow.

The colours are the first two slots of the reference palette of the data visualisation method. Text never uses a
series colour. Hollow and filled dots, labels and the CSV files carry the meaning without colour.

## Limits

- Static SVG files: no hover and no dark version. The CSV files are the table view.
- Figures of one machine and of single runs. Only the second figure shows uncertainty, and the fourth shows that a
  single-run interval does not cover the drift between runs.
- The analytical charts of `experiments/plot_models.py` and the GPU results of P09 and P10 are not redrawn here.
- The figures were inspected through ImageMagick only, not in a browser.

## Run again

```sh
python3 experiments/report_figures.py           # write docs/research/figures
python3 experiments/report_figures.py --check   # 0 problems when everything is reproduced
```
