| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over 1 worker |
|---|---:|---|---:|---:|---:|---:|
| uniform | 1000000 | std | 20.225 | 2.254 | 1.00 |  |
| uniform | 1000000 | sequential | 63.684 | 1.651 | 0.32 |  |
| uniform | 1000000 | parallel-1 | 64.327 | 1.824 | 0.31 | 1.00 |
| uniform | 1000000 | parallel-2 | 33.141 | 2.377 | 0.61 | 1.94 |
| uniform | 1000000 | parallel-4 | 18.270 | 1.198 | 1.11 | 3.52 |
| uniform | 1000000 | parallel-8 | 15.135 | 1.682 | 1.34 | 4.25 |
| uniform | 1000000 | parallel-12 | 13.209 | 1.264 | 1.53 | 4.87 |
| log-uniform | 1000000 | std | 20.192 | 2.146 | 1.00 |  |
| log-uniform | 1000000 | sequential | 62.492 | 1.337 | 0.32 |  |
| log-uniform | 1000000 | parallel-1 | 63.445 | 1.056 | 0.32 | 1.00 |
| log-uniform | 1000000 | parallel-2 | 32.902 | 2.963 | 0.61 | 1.93 |
| log-uniform | 1000000 | parallel-4 | 21.850 | 2.578 | 0.92 | 2.90 |
| log-uniform | 1000000 | parallel-8 | 15.081 | 0.987 | 1.34 | 4.21 |
| log-uniform | 1000000 | parallel-12 | 13.431 | 0.217 | 1.50 | 4.72 |
| normal | 1000000 | std | 19.934 | 0.756 | 1.00 |  |
| normal | 1000000 | sequential | 62.977 | 2.895 | 0.32 |  |
| normal | 1000000 | parallel-1 | 64.261 | 2.858 | 0.31 | 1.00 |
| normal | 1000000 | parallel-2 | 33.497 | 0.839 | 0.60 | 1.92 |
| normal | 1000000 | parallel-4 | 17.637 | 0.922 | 1.13 | 3.64 |
| normal | 1000000 | parallel-8 | 14.728 | 0.690 | 1.35 | 4.36 |
| normal | 1000000 | parallel-12 | 12.978 | 2.109 | 1.54 | 4.95 |
| lognormal | 1000000 | std | 17.987 | 0.589 | 1.00 |  |
| lognormal | 1000000 | sequential | 61.686 | 1.754 | 0.29 |  |
| lognormal | 1000000 | parallel-1 | 62.250 | 1.391 | 0.29 | 1.00 |
| lognormal | 1000000 | parallel-2 | 33.707 | 2.310 | 0.53 | 1.85 |
| lognormal | 1000000 | parallel-4 | 18.385 | 1.170 | 0.98 | 3.39 |
| lognormal | 1000000 | parallel-8 | 14.390 | 0.597 | 1.25 | 4.33 |
| lognormal | 1000000 | parallel-12 | 12.263 | 1.900 | 1.47 | 5.08 |
| exponential | 1000000 | std | 19.364 | 0.255 | 1.00 |  |
| exponential | 1000000 | sequential | 63.710 | 1.774 | 0.30 |  |
| exponential | 1000000 | parallel-1 | 62.615 | 1.267 | 0.31 | 1.00 |
| exponential | 1000000 | parallel-2 | 32.832 | 1.131 | 0.59 | 1.91 |
| exponential | 1000000 | parallel-4 | 18.069 | 1.582 | 1.07 | 3.47 |
| exponential | 1000000 | parallel-8 | 14.353 | 1.617 | 1.35 | 4.36 |
| exponential | 1000000 | parallel-12 | 12.406 | 0.638 | 1.56 | 5.05 |
| pareto | 1000000 | std | 4.469 | 0.385 | 1.00 |  |
| pareto | 1000000 | sequential | 51.036 | 1.358 | 0.09 |  |
| pareto | 1000000 | parallel-1 | 51.113 | 0.598 | 0.09 | 1.00 |
| pareto | 1000000 | parallel-2 | 28.546 | 1.167 | 0.16 | 1.79 |
| pareto | 1000000 | parallel-4 | 16.307 | 1.363 | 0.27 | 3.13 |
| pareto | 1000000 | parallel-8 | 14.038 | 0.517 | 0.32 | 3.64 |
| pareto | 1000000 | parallel-12 | 13.464 | 0.624 | 0.33 | 3.80 |
| zipf | 1000000 | std | 13.430 | 0.224 | 1.00 |  |
| zipf | 1000000 | sequential | 87.231 | 2.212 | 0.15 |  |
| zipf | 1000000 | parallel-1 | 86.661 | 2.384 | 0.15 | 1.00 |
| zipf | 1000000 | parallel-2 | 46.184 | 1.309 | 0.29 | 1.88 |
| zipf | 1000000 | parallel-4 | 26.292 | 3.938 | 0.51 | 3.30 |
| zipf | 1000000 | parallel-8 | 19.714 | 0.814 | 0.68 | 4.40 |
| zipf | 1000000 | parallel-12 | 18.187 | 0.643 | 0.74 | 4.77 |
| multimodal | 1000000 | std | 12.453 | 2.570 | 1.00 |  |
| multimodal | 1000000 | sequential | 96.719 | 2.631 | 0.13 |  |
| multimodal | 1000000 | parallel-1 | 96.672 | 3.142 | 0.13 | 1.00 |
| multimodal | 1000000 | parallel-2 | 52.132 | 3.078 | 0.24 | 1.85 |
| multimodal | 1000000 | parallel-4 | 27.375 | 3.828 | 0.45 | 3.53 |
| multimodal | 1000000 | parallel-8 | 20.574 | 1.501 | 0.61 | 4.70 |
| multimodal | 1000000 | parallel-12 | 19.355 | 1.141 | 0.64 | 4.99 |
| duplicates | 1000000 | std | 2.976 | 0.075 | 1.00 |  |
| duplicates | 1000000 | sequential | 67.064 | 1.631 | 0.04 |  |
| duplicates | 1000000 | parallel-1 | 65.274 | 2.021 | 0.05 | 1.00 |
| duplicates | 1000000 | parallel-2 | 36.579 | 2.782 | 0.08 | 1.78 |
| duplicates | 1000000 | parallel-4 | 20.280 | 1.904 | 0.15 | 3.22 |
| duplicates | 1000000 | parallel-8 | 16.648 | 0.499 | 0.18 | 3.92 |
| duplicates | 1000000 | parallel-12 | 15.554 | 0.916 | 0.19 | 4.20 |
| constant | 1000000 | std | 0.825 | 0.010 | 1.00 |  |
| constant | 1000000 | sequential | 3.100 | 0.009 | 0.27 |  |
| constant | 1000000 | parallel-1 | 3.036 | 0.067 | 0.27 | 1.00 |
| constant | 1000000 | parallel-2 | 1.640 | 0.022 | 0.50 | 1.85 |
| constant | 1000000 | parallel-4 | 0.948 | 0.030 | 0.87 | 3.20 |
| constant | 1000000 | parallel-8 | 0.918 | 0.068 | 0.90 | 3.31 |
| constant | 1000000 | parallel-12 | 0.884 | 0.071 | 0.93 | 3.44 |
| clusters | 1000000 | std | 8.360 | 0.802 | 1.00 |  |
| clusters | 1000000 | sequential | 83.844 | 2.146 | 0.10 |  |
| clusters | 1000000 | parallel-1 | 83.119 | 1.134 | 0.10 | 1.00 |
| clusters | 1000000 | parallel-2 | 44.623 | 0.714 | 0.19 | 1.86 |
| clusters | 1000000 | parallel-4 | 24.412 | 1.598 | 0.34 | 3.40 |
| clusters | 1000000 | parallel-8 | 18.030 | 0.720 | 0.46 | 4.61 |
| clusters | 1000000 | parallel-12 | 17.904 | 1.793 | 0.47 | 4.64 |
| sorted | 1000000 | std | 0.797 | 0.037 | 1.00 |  |
| sorted | 1000000 | sequential | 49.859 | 0.356 | 0.02 |  |
| sorted | 1000000 | parallel-1 | 50.522 | 1.797 | 0.02 | 1.00 |
| sorted | 1000000 | parallel-2 | 27.349 | 0.938 | 0.03 | 1.85 |
| sorted | 1000000 | parallel-4 | 15.075 | 1.539 | 0.05 | 3.35 |
| sorted | 1000000 | parallel-8 | 11.547 | 0.449 | 0.07 | 4.38 |
| sorted | 1000000 | parallel-12 | 10.927 | 0.168 | 0.07 | 4.62 |
| reverse | 1000000 | std | 1.527 | 0.036 | 1.00 |  |
| reverse | 1000000 | sequential | 50.207 | 1.314 | 0.03 |  |
| reverse | 1000000 | parallel-1 | 51.599 | 1.332 | 0.03 | 1.00 |
| reverse | 1000000 | parallel-2 | 27.722 | 0.769 | 0.06 | 1.86 |
| reverse | 1000000 | parallel-4 | 17.445 | 2.892 | 0.09 | 2.96 |
| reverse | 1000000 | parallel-8 | 12.259 | 0.528 | 0.12 | 4.21 |
| reverse | 1000000 | parallel-12 | 11.480 | 1.031 | 0.13 | 4.49 |
