# Analytical experiments
From repository root run python3 experiments/models.py, python3 experiments/extra_scenarios.py, python3 experiments/plot_models.py and python3 -m unittest discover -s experiments. Open simulator.html locally. These are analytical models, not implementation benchmarks. Inspect test_matrix.json before executing empirical campaigns. Record commands, versions and raw outputs; do not relabel estimates as measurements.

## Interactive experiments
| Model | Parameters | Interpretation |
|---|---|---|
| [Dual grid](dual-grid.html) | bins, range, distribution | expected interval masses |
| [Recursive load](recursive-load.html) | workers, tolerance, depth | illustrative task populations |
| [Scaling](scaling.html) | exponent, overhead | hypothetical speedup |
| [GPU transfer](gpu-transfer.html) | size, passes, bandwidth | traffic-only time estimates |
| [General simulator](simulator.html) | model controls | analytical exploration |
