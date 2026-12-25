| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over 1 worker |
|---|---:|---|---:|---:|---:|---:|
| uniform | 1000 | std | 0.009 | 0.001 | 1.00 |  |
| uniform | 1000 | sequential | 0.012 | 0.000 | 0.74 |  |
| uniform | 1000 | parallel-1 | 0.019 | 0.001 | 0.47 | 1.00 |
| uniform | 1000 | parallel-2 | 0.019 | 0.001 | 0.47 | 0.98 |
| uniform | 1000 | parallel-4 | 0.021 | 0.001 | 0.43 | 0.90 |
| uniform | 1000 | parallel-8 | 0.031 | 0.004 | 0.28 | 0.60 |
| uniform | 1000 | parallel-12 | 0.021 | 0.001 | 0.41 | 0.87 |
| log-uniform | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| log-uniform | 1000 | sequential | 0.012 | 0.000 | 0.74 |  |
| log-uniform | 1000 | parallel-1 | 0.018 | 0.001 | 0.48 | 1.00 |
| log-uniform | 1000 | parallel-2 | 0.019 | 0.000 | 0.46 | 0.96 |
| log-uniform | 1000 | parallel-4 | 0.020 | 0.001 | 0.43 | 0.91 |
| log-uniform | 1000 | parallel-8 | 0.020 | 0.000 | 0.44 | 0.92 |
| log-uniform | 1000 | parallel-12 | 0.021 | 0.001 | 0.42 | 0.87 |
| normal | 1000 | std | 0.012 | 0.006 | 1.00 |  |
| normal | 1000 | sequential | 0.016 | 0.008 | 0.75 |  |
| normal | 1000 | parallel-1 | 0.019 | 0.001 | 0.64 | 1.00 |
| normal | 1000 | parallel-2 | 0.022 | 0.008 | 0.55 | 0.86 |
| normal | 1000 | parallel-4 | 0.021 | 0.001 | 0.56 | 0.88 |
| normal | 1000 | parallel-8 | 0.021 | 0.001 | 0.57 | 0.90 |
| normal | 1000 | parallel-12 | 0.021 | 0.002 | 0.57 | 0.90 |
| lognormal | 1000 | std | 0.009 | 0.002 | 1.00 |  |
| lognormal | 1000 | sequential | 0.011 | 0.000 | 0.76 |  |
| lognormal | 1000 | parallel-1 | 0.018 | 0.001 | 0.48 | 1.00 |
| lognormal | 1000 | parallel-2 | 0.019 | 0.001 | 0.45 | 0.95 |
| lognormal | 1000 | parallel-4 | 0.020 | 0.010 | 0.42 | 0.89 |
| lognormal | 1000 | parallel-8 | 0.024 | 0.009 | 0.37 | 0.77 |
| lognormal | 1000 | parallel-12 | 0.020 | 0.001 | 0.43 | 0.89 |
| exponential | 1000 | std | 0.009 | 0.005 | 1.00 |  |
| exponential | 1000 | sequential | 0.012 | 0.000 | 0.75 |  |
| exponential | 1000 | parallel-1 | 0.018 | 0.001 | 0.47 | 1.00 |
| exponential | 1000 | parallel-2 | 0.020 | 0.000 | 0.44 | 0.94 |
| exponential | 1000 | parallel-4 | 0.020 | 0.003 | 0.43 | 0.93 |
| exponential | 1000 | parallel-8 | 0.031 | 0.001 | 0.28 | 0.60 |
| exponential | 1000 | parallel-12 | 0.019 | 0.000 | 0.45 | 0.96 |
| pareto | 1000 | std | 0.005 | 0.000 | 1.00 |  |
| pareto | 1000 | sequential | 0.007 | 0.001 | 0.61 |  |
| pareto | 1000 | parallel-1 | 0.015 | 0.002 | 0.30 | 1.00 |
| pareto | 1000 | parallel-2 | 0.021 | 0.006 | 0.22 | 0.72 |
| pareto | 1000 | parallel-4 | 0.016 | 0.002 | 0.29 | 0.96 |
| pareto | 1000 | parallel-8 | 0.020 | 0.006 | 0.23 | 0.76 |
| pareto | 1000 | parallel-12 | 0.017 | 0.003 | 0.26 | 0.87 |
| zipf | 1000 | std | 0.009 | 0.002 | 1.00 |  |
| zipf | 1000 | sequential | 0.011 | 0.001 | 0.77 |  |
| zipf | 1000 | parallel-1 | 0.017 | 0.001 | 0.50 | 1.00 |
| zipf | 1000 | parallel-2 | 0.018 | 0.000 | 0.49 | 0.98 |
| zipf | 1000 | parallel-4 | 0.019 | 0.001 | 0.44 | 0.89 |
| zipf | 1000 | parallel-8 | 0.023 | 0.008 | 0.37 | 0.73 |
| zipf | 1000 | parallel-12 | 0.020 | 0.001 | 0.42 | 0.84 |
| multimodal | 1000 | std | 0.008 | 0.001 | 1.00 |  |
| multimodal | 1000 | sequential | 0.011 | 0.001 | 0.73 |  |
| multimodal | 1000 | parallel-1 | 0.017 | 0.001 | 0.46 | 1.00 |
| multimodal | 1000 | parallel-2 | 0.018 | 0.000 | 0.45 | 0.96 |
| multimodal | 1000 | parallel-4 | 0.020 | 0.001 | 0.40 | 0.86 |
| multimodal | 1000 | parallel-8 | 0.024 | 0.008 | 0.33 | 0.71 |
| multimodal | 1000 | parallel-12 | 0.020 | 0.000 | 0.40 | 0.86 |
| duplicates | 1000 | std | 0.004 | 0.001 | 1.00 |  |
| duplicates | 1000 | sequential | 0.007 | 0.002 | 0.50 |  |
| duplicates | 1000 | parallel-1 | 0.015 | 0.007 | 0.24 | 1.00 |
| duplicates | 1000 | parallel-2 | 0.015 | 0.005 | 0.24 | 0.98 |
| duplicates | 1000 | parallel-4 | 0.021 | 0.006 | 0.17 | 0.71 |
| duplicates | 1000 | parallel-8 | 0.015 | 0.002 | 0.23 | 0.96 |
| duplicates | 1000 | parallel-12 | 0.016 | 0.003 | 0.23 | 0.94 |
| constant | 1000 | std | 0.001 | 0.000 | 1.00 |  |
| constant | 1000 | sequential | 0.003 | 0.001 | 0.25 |  |
| constant | 1000 | parallel-1 | 0.012 | 0.002 | 0.06 | 1.00 |
| constant | 1000 | parallel-2 | 0.011 | 0.002 | 0.06 | 1.12 |
| constant | 1000 | parallel-4 | 0.011 | 0.002 | 0.06 | 1.09 |
| constant | 1000 | parallel-8 | 0.012 | 0.002 | 0.06 | 1.01 |
| constant | 1000 | parallel-12 | 0.014 | 0.002 | 0.05 | 0.88 |
| clusters | 1000 | std | 0.006 | 0.002 | 1.00 |  |
| clusters | 1000 | sequential | 0.008 | 0.003 | 0.68 |  |
| clusters | 1000 | parallel-1 | 0.016 | 0.007 | 0.36 | 1.00 |
| clusters | 1000 | parallel-2 | 0.017 | 0.002 | 0.33 | 0.93 |
| clusters | 1000 | parallel-4 | 0.017 | 0.011 | 0.33 | 0.92 |
| clusters | 1000 | parallel-8 | 0.023 | 0.005 | 0.24 | 0.67 |
| clusters | 1000 | parallel-12 | 0.021 | 0.009 | 0.26 | 0.73 |
| sorted | 1000 | std | 0.001 | 0.000 | 1.00 |  |
| sorted | 1000 | sequential | 0.004 | 0.002 | 0.29 |  |
| sorted | 1000 | parallel-1 | 0.011 | 0.003 | 0.12 | 1.00 |
| sorted | 1000 | parallel-2 | 0.012 | 0.001 | 0.11 | 0.93 |
| sorted | 1000 | parallel-4 | 0.012 | 0.001 | 0.11 | 0.89 |
| sorted | 1000 | parallel-8 | 0.012 | 0.001 | 0.11 | 0.91 |
| sorted | 1000 | parallel-12 | 0.014 | 0.003 | 0.09 | 0.77 |
| reverse | 1000 | std | 0.001 | 0.001 | 1.00 |  |
| reverse | 1000 | sequential | 0.006 | 0.003 | 0.20 |  |
| reverse | 1000 | parallel-1 | 0.012 | 0.003 | 0.09 | 1.00 |
| reverse | 1000 | parallel-2 | 0.013 | 0.004 | 0.09 | 0.92 |
| reverse | 1000 | parallel-4 | 0.014 | 0.003 | 0.08 | 0.86 |
| reverse | 1000 | parallel-8 | 0.012 | 0.001 | 0.09 | 1.00 |
| reverse | 1000 | parallel-12 | 0.012 | 0.000 | 0.09 | 1.01 |
| uniform | 10000 | std | 0.129 | 0.004 | 1.00 |  |
| uniform | 10000 | sequential | 0.469 | 0.012 | 0.27 |  |
| uniform | 10000 | parallel-1 | 0.651 | 0.270 | 0.20 | 1.00 |
| uniform | 10000 | parallel-2 | 0.458 | 0.025 | 0.28 | 1.42 |
| uniform | 10000 | parallel-4 | 0.427 | 0.020 | 0.30 | 1.52 |
| uniform | 10000 | parallel-8 | 0.420 | 0.017 | 0.31 | 1.55 |
| uniform | 10000 | parallel-12 | 0.590 | 0.012 | 0.22 | 1.10 |
| log-uniform | 10000 | std | 0.123 | 0.001 | 1.00 |  |
| log-uniform | 10000 | sequential | 0.458 | 0.006 | 0.27 |  |
| log-uniform | 10000 | parallel-1 | 0.477 | 0.006 | 0.26 | 1.00 |
| log-uniform | 10000 | parallel-2 | 0.427 | 0.008 | 0.29 | 1.12 |
| log-uniform | 10000 | parallel-4 | 0.397 | 0.003 | 0.31 | 1.20 |
| log-uniform | 10000 | parallel-8 | 0.417 | 0.008 | 0.30 | 1.14 |
| log-uniform | 10000 | parallel-12 | 0.399 | 0.009 | 0.31 | 1.19 |
| normal | 10000 | std | 0.123 | 0.001 | 1.00 |  |
| normal | 10000 | sequential | 0.449 | 0.004 | 0.27 |  |
| normal | 10000 | parallel-1 | 0.467 | 0.003 | 0.26 | 1.00 |
| normal | 10000 | parallel-2 | 0.414 | 0.006 | 0.30 | 1.13 |
| normal | 10000 | parallel-4 | 0.396 | 0.021 | 0.31 | 1.18 |
| normal | 10000 | parallel-8 | 0.385 | 0.005 | 0.32 | 1.21 |
| normal | 10000 | parallel-12 | 0.384 | 0.007 | 0.32 | 1.22 |
| lognormal | 10000 | std | 0.128 | 0.002 | 1.00 |  |
| lognormal | 10000 | sequential | 0.459 | 0.007 | 0.28 |  |
| lognormal | 10000 | parallel-1 | 0.477 | 0.003 | 0.27 | 1.00 |
| lognormal | 10000 | parallel-2 | 0.422 | 0.005 | 0.30 | 1.13 |
| lognormal | 10000 | parallel-4 | 0.406 | 0.037 | 0.31 | 1.17 |
| lognormal | 10000 | parallel-8 | 0.398 | 0.011 | 0.32 | 1.20 |
| lognormal | 10000 | parallel-12 | 0.398 | 0.006 | 0.32 | 1.20 |
| exponential | 10000 | std | 0.124 | 0.004 | 1.00 |  |
| exponential | 10000 | sequential | 0.449 | 0.005 | 0.28 |  |
| exponential | 10000 | parallel-1 | 0.469 | 0.012 | 0.26 | 1.00 |
| exponential | 10000 | parallel-2 | 0.418 | 0.059 | 0.30 | 1.12 |
| exponential | 10000 | parallel-4 | 0.396 | 0.021 | 0.31 | 1.18 |
| exponential | 10000 | parallel-8 | 0.381 | 0.009 | 0.33 | 1.23 |
| exponential | 10000 | parallel-12 | 0.379 | 0.011 | 0.33 | 1.24 |
| pareto | 10000 | std | 0.036 | 0.004 | 1.00 |  |
| pareto | 10000 | sequential | 0.578 | 0.021 | 0.06 |  |
| pareto | 10000 | parallel-1 | 0.586 | 0.027 | 0.06 | 1.00 |
| pareto | 10000 | parallel-2 | 0.586 | 0.020 | 0.06 | 1.00 |
| pareto | 10000 | parallel-4 | 0.581 | 0.016 | 0.06 | 1.01 |
| pareto | 10000 | parallel-8 | 0.587 | 0.017 | 0.06 | 1.00 |
| pareto | 10000 | parallel-12 | 0.600 | 0.027 | 0.06 | 0.98 |
| zipf | 10000 | std | 0.107 | 0.003 | 1.00 |  |
| zipf | 10000 | sequential | 0.905 | 0.021 | 0.12 |  |
| zipf | 10000 | parallel-1 | 0.924 | 0.065 | 0.12 | 1.00 |
| zipf | 10000 | parallel-2 | 0.886 | 0.029 | 0.12 | 1.04 |
| zipf | 10000 | parallel-4 | 0.878 | 0.024 | 0.12 | 1.05 |
| zipf | 10000 | parallel-8 | 0.899 | 0.065 | 0.12 | 1.03 |
| zipf | 10000 | parallel-12 | 0.903 | 0.017 | 0.12 | 1.02 |
| multimodal | 10000 | std | 0.113 | 0.001 | 1.00 |  |
| multimodal | 10000 | sequential | 0.998 | 0.004 | 0.11 |  |
| multimodal | 10000 | parallel-1 | 1.067 | 0.013 | 0.11 | 1.00 |
| multimodal | 10000 | parallel-2 | 1.011 | 0.015 | 0.11 | 1.06 |
| multimodal | 10000 | parallel-4 | 1.067 | 0.043 | 0.11 | 1.00 |
| multimodal | 10000 | parallel-8 | 0.980 | 0.009 | 0.12 | 1.09 |
| multimodal | 10000 | parallel-12 | 0.991 | 0.054 | 0.11 | 1.08 |
| duplicates | 10000 | std | 0.021 | 0.001 | 1.00 |  |
| duplicates | 10000 | sequential | 0.744 | 0.006 | 0.03 |  |
| duplicates | 10000 | parallel-1 | 0.782 | 0.025 | 0.03 | 1.00 |
| duplicates | 10000 | parallel-2 | 0.790 | 0.039 | 0.03 | 0.99 |
| duplicates | 10000 | parallel-4 | 0.820 | 0.040 | 0.03 | 0.95 |
| duplicates | 10000 | parallel-8 | 0.815 | 0.029 | 0.03 | 0.96 |
| duplicates | 10000 | parallel-12 | 0.927 | 0.252 | 0.02 | 0.84 |
| constant | 10000 | std | 0.006 | 0.000 | 1.00 |  |
| constant | 10000 | sequential | 0.026 | 0.000 | 0.23 |  |
| constant | 10000 | parallel-1 | 0.030 | 0.001 | 0.19 | 1.00 |
| constant | 10000 | parallel-2 | 0.031 | 0.006 | 0.19 | 0.98 |
| constant | 10000 | parallel-4 | 0.031 | 0.000 | 0.19 | 0.97 |
| constant | 10000 | parallel-8 | 0.031 | 0.000 | 0.19 | 0.98 |
| constant | 10000 | parallel-12 | 0.031 | 0.001 | 0.19 | 0.98 |
| clusters | 10000 | std | 0.061 | 0.013 | 1.00 |  |
| clusters | 10000 | sequential | 0.973 | 0.102 | 0.06 |  |
| clusters | 10000 | parallel-1 | 1.205 | 0.427 | 0.05 | 1.00 |
| clusters | 10000 | parallel-2 | 1.062 | 0.465 | 0.06 | 1.14 |
| clusters | 10000 | parallel-4 | 0.973 | 0.388 | 0.06 | 1.24 |
| clusters | 10000 | parallel-8 | 0.976 | 0.116 | 0.06 | 1.24 |
| clusters | 10000 | parallel-12 | 1.018 | 0.172 | 0.06 | 1.18 |
| sorted | 10000 | std | 0.009 | 0.004 | 1.00 |  |
| sorted | 10000 | sequential | 0.429 | 0.180 | 0.02 |  |
| sorted | 10000 | parallel-1 | 0.431 | 0.024 | 0.02 | 1.00 |
| sorted | 10000 | parallel-2 | 0.420 | 0.037 | 0.02 | 1.03 |
| sorted | 10000 | parallel-4 | 0.421 | 0.019 | 0.02 | 1.02 |
| sorted | 10000 | parallel-8 | 0.429 | 0.012 | 0.02 | 1.01 |
| sorted | 10000 | parallel-12 | 0.612 | 0.223 | 0.01 | 0.70 |
| reverse | 10000 | std | 0.011 | 0.007 | 1.00 |  |
| reverse | 10000 | sequential | 0.382 | 0.168 | 0.03 |  |
| reverse | 10000 | parallel-1 | 0.416 | 0.026 | 0.03 | 1.00 |
| reverse | 10000 | parallel-2 | 0.568 | 0.153 | 0.02 | 0.73 |
| reverse | 10000 | parallel-4 | 0.384 | 0.039 | 0.03 | 1.08 |
| reverse | 10000 | parallel-8 | 0.387 | 0.007 | 0.03 | 1.08 |
| reverse | 10000 | parallel-12 | 0.390 | 0.016 | 0.03 | 1.07 |
| uniform | 100000 | std | 1.591 | 0.682 | 1.00 |  |
| uniform | 100000 | sequential | 4.288 | 2.116 | 0.37 |  |
| uniform | 100000 | parallel-1 | 4.303 | 0.094 | 0.37 | 1.00 |
| uniform | 100000 | parallel-2 | 2.763 | 0.112 | 0.58 | 1.56 |
| uniform | 100000 | parallel-4 | 2.476 | 0.204 | 0.64 | 1.74 |
| uniform | 100000 | parallel-8 | 2.885 | 0.576 | 0.55 | 1.49 |
| uniform | 100000 | parallel-12 | 2.348 | 0.095 | 0.68 | 1.83 |
| log-uniform | 100000 | std | 1.530 | 0.028 | 1.00 |  |
| log-uniform | 100000 | sequential | 4.009 | 0.094 | 0.38 |  |
| log-uniform | 100000 | parallel-1 | 4.143 | 0.139 | 0.37 | 1.00 |
| log-uniform | 100000 | parallel-2 | 2.665 | 0.095 | 0.57 | 1.55 |
| log-uniform | 100000 | parallel-4 | 3.416 | 0.092 | 0.45 | 1.21 |
| log-uniform | 100000 | parallel-8 | 2.280 | 0.096 | 0.67 | 1.82 |
| log-uniform | 100000 | parallel-12 | 2.213 | 0.082 | 0.69 | 1.87 |
| normal | 100000 | std | 1.649 | 0.152 | 1.00 |  |
| normal | 100000 | sequential | 4.349 | 0.322 | 0.38 |  |
| normal | 100000 | parallel-1 | 4.390 | 0.357 | 0.38 | 1.00 |
| normal | 100000 | parallel-2 | 2.922 | 0.270 | 0.56 | 1.50 |
| normal | 100000 | parallel-4 | 2.679 | 0.597 | 0.62 | 1.64 |
| normal | 100000 | parallel-8 | 2.547 | 0.670 | 0.65 | 1.72 |
| normal | 100000 | parallel-12 | 2.328 | 0.429 | 0.71 | 1.89 |
| lognormal | 100000 | std | 1.714 | 0.292 | 1.00 |  |
| lognormal | 100000 | sequential | 4.443 | 0.455 | 0.39 |  |
| lognormal | 100000 | parallel-1 | 4.281 | 0.537 | 0.40 | 1.00 |
| lognormal | 100000 | parallel-2 | 2.837 | 0.481 | 0.60 | 1.51 |
| lognormal | 100000 | parallel-4 | 2.472 | 0.267 | 0.69 | 1.73 |
| lognormal | 100000 | parallel-8 | 2.340 | 0.163 | 0.73 | 1.83 |
| lognormal | 100000 | parallel-12 | 2.256 | 0.187 | 0.76 | 1.90 |
| exponential | 100000 | std | 1.562 | 0.014 | 1.00 |  |
| exponential | 100000 | sequential | 4.066 | 0.058 | 0.38 |  |
| exponential | 100000 | parallel-1 | 4.127 | 0.082 | 0.38 | 1.00 |
| exponential | 100000 | parallel-2 | 2.635 | 0.054 | 0.59 | 1.57 |
| exponential | 100000 | parallel-4 | 2.374 | 0.081 | 0.66 | 1.74 |
| exponential | 100000 | parallel-8 | 2.232 | 0.040 | 0.70 | 1.85 |
| exponential | 100000 | parallel-12 | 2.252 | 0.065 | 0.69 | 1.83 |
| pareto | 100000 | std | 0.378 | 0.015 | 1.00 |  |
| pareto | 100000 | sequential | 4.535 | 0.106 | 0.08 |  |
| pareto | 100000 | parallel-1 | 4.724 | 0.166 | 0.08 | 1.00 |
| pareto | 100000 | parallel-2 | 3.165 | 0.089 | 0.12 | 1.49 |
| pareto | 100000 | parallel-4 | 3.150 | 0.087 | 0.12 | 1.50 |
| pareto | 100000 | parallel-8 | 3.271 | 0.064 | 0.12 | 1.44 |
| pareto | 100000 | parallel-12 | 3.273 | 0.097 | 0.12 | 1.44 |
| zipf | 100000 | std | 1.246 | 0.030 | 1.00 |  |
| zipf | 100000 | sequential | 7.799 | 0.741 | 0.16 |  |
| zipf | 100000 | parallel-1 | 7.820 | 0.244 | 0.16 | 1.00 |
| zipf | 100000 | parallel-2 | 5.143 | 0.057 | 0.24 | 1.52 |
| zipf | 100000 | parallel-4 | 4.895 | 0.204 | 0.25 | 1.60 |
| zipf | 100000 | parallel-8 | 4.915 | 0.123 | 0.25 | 1.59 |
| zipf | 100000 | parallel-12 | 4.841 | 0.205 | 0.26 | 1.62 |
| multimodal | 100000 | std | 1.090 | 0.046 | 1.00 |  |
| multimodal | 100000 | sequential | 8.226 | 0.383 | 0.13 |  |
| multimodal | 100000 | parallel-1 | 8.766 | 0.921 | 0.12 | 1.00 |
| multimodal | 100000 | parallel-2 | 5.657 | 0.392 | 0.19 | 1.55 |
| multimodal | 100000 | parallel-4 | 5.567 | 0.562 | 0.20 | 1.57 |
| multimodal | 100000 | parallel-8 | 5.503 | 0.443 | 0.20 | 1.59 |
| multimodal | 100000 | parallel-12 | 5.477 | 0.214 | 0.20 | 1.60 |
| duplicates | 100000 | std | 0.268 | 0.010 | 1.00 |  |
| duplicates | 100000 | sequential | 6.661 | 0.220 | 0.04 |  |
| duplicates | 100000 | parallel-1 | 6.817 | 0.632 | 0.04 | 1.00 |
| duplicates | 100000 | parallel-2 | 4.999 | 0.138 | 0.05 | 1.36 |
| duplicates | 100000 | parallel-4 | 4.993 | 0.182 | 0.05 | 1.37 |
| duplicates | 100000 | parallel-8 | 5.081 | 0.243 | 0.05 | 1.34 |
| duplicates | 100000 | parallel-12 | 4.645 | 0.219 | 0.06 | 1.47 |
| constant | 100000 | std | 0.076 | 0.003 | 1.00 |  |
| constant | 100000 | sequential | 0.284 | 0.011 | 0.27 |  |
| constant | 100000 | parallel-1 | 0.267 | 0.006 | 0.28 | 1.00 |
| constant | 100000 | parallel-2 | 0.183 | 0.008 | 0.42 | 1.46 |
| constant | 100000 | parallel-4 | 0.182 | 0.012 | 0.42 | 1.47 |
| constant | 100000 | parallel-8 | 0.221 | 0.009 | 0.34 | 1.21 |
| constant | 100000 | parallel-12 | 0.216 | 0.043 | 0.35 | 1.24 |
| clusters | 100000 | std | 0.704 | 0.077 | 1.00 |  |
| clusters | 100000 | sequential | 7.747 | 0.784 | 0.09 |  |
| clusters | 100000 | parallel-1 | 7.639 | 0.298 | 0.09 | 1.00 |
| clusters | 100000 | parallel-2 | 5.033 | 0.090 | 0.14 | 1.52 |
| clusters | 100000 | parallel-4 | 5.016 | 0.129 | 0.14 | 1.52 |
| clusters | 100000 | parallel-8 | 4.904 | 0.085 | 0.14 | 1.56 |
| clusters | 100000 | parallel-12 | 4.955 | 0.093 | 0.14 | 1.54 |
| sorted | 100000 | std | 0.076 | 0.009 | 1.00 |  |
| sorted | 100000 | sequential | 2.963 | 0.082 | 0.03 |  |
| sorted | 100000 | parallel-1 | 3.071 | 0.112 | 0.02 | 1.00 |
| sorted | 100000 | parallel-2 | 1.991 | 0.064 | 0.04 | 1.54 |
| sorted | 100000 | parallel-4 | 1.992 | 0.037 | 0.04 | 1.54 |
| sorted | 100000 | parallel-8 | 1.950 | 0.047 | 0.04 | 1.57 |
| sorted | 100000 | parallel-12 | 1.943 | 0.091 | 0.04 | 1.58 |
| reverse | 100000 | std | 0.128 | 0.035 | 1.00 |  |
| reverse | 100000 | sequential | 3.363 | 0.206 | 0.04 |  |
| reverse | 100000 | parallel-1 | 3.425 | 0.079 | 0.04 | 1.00 |
| reverse | 100000 | parallel-2 | 2.888 | 0.949 | 0.04 | 1.19 |
| reverse | 100000 | parallel-4 | 2.332 | 0.127 | 0.05 | 1.47 |
| reverse | 100000 | parallel-8 | 2.167 | 0.132 | 0.06 | 1.58 |
| reverse | 100000 | parallel-12 | 2.225 | 0.171 | 0.06 | 1.54 |
| uniform | 1000000 | std | 19.501 | 1.183 | 1.00 |  |
| uniform | 1000000 | sequential | 63.456 | 2.138 | 0.31 |  |
| uniform | 1000000 | parallel-1 | 64.871 | 3.270 | 0.30 | 1.00 |
| uniform | 1000000 | parallel-2 | 34.405 | 1.399 | 0.57 | 1.89 |
| uniform | 1000000 | parallel-4 | 18.593 | 1.474 | 1.05 | 3.49 |
| uniform | 1000000 | parallel-8 | 14.190 | 0.724 | 1.37 | 4.57 |
| uniform | 1000000 | parallel-12 | 14.068 | 0.867 | 1.39 | 4.61 |
| log-uniform | 1000000 | std | 19.568 | 1.556 | 1.00 |  |
| log-uniform | 1000000 | sequential | 61.262 | 1.999 | 0.32 |  |
| log-uniform | 1000000 | parallel-1 | 62.312 | 0.985 | 0.31 | 1.00 |
| log-uniform | 1000000 | parallel-2 | 31.909 | 0.891 | 0.61 | 1.95 |
| log-uniform | 1000000 | parallel-4 | 17.605 | 1.248 | 1.11 | 3.54 |
| log-uniform | 1000000 | parallel-8 | 14.518 | 1.896 | 1.35 | 4.29 |
| log-uniform | 1000000 | parallel-12 | 13.332 | 0.874 | 1.47 | 4.67 |
| normal | 1000000 | std | 18.868 | 0.524 | 1.00 |  |
| normal | 1000000 | sequential | 62.760 | 3.491 | 0.30 |  |
| normal | 1000000 | parallel-1 | 63.919 | 2.575 | 0.30 | 1.00 |
| normal | 1000000 | parallel-2 | 33.048 | 1.490 | 0.57 | 1.93 |
| normal | 1000000 | parallel-4 | 18.630 | 6.354 | 1.01 | 3.43 |
| normal | 1000000 | parallel-8 | 14.442 | 1.144 | 1.31 | 4.43 |
| normal | 1000000 | parallel-12 | 13.353 | 2.393 | 1.41 | 4.79 |
| lognormal | 1000000 | std | 18.201 | 0.649 | 1.00 |  |
| lognormal | 1000000 | sequential | 62.109 | 1.477 | 0.29 |  |
| lognormal | 1000000 | parallel-1 | 64.778 | 5.736 | 0.28 | 1.00 |
| lognormal | 1000000 | parallel-2 | 33.619 | 2.028 | 0.54 | 1.93 |
| lognormal | 1000000 | parallel-4 | 18.061 | 1.222 | 1.01 | 3.59 |
| lognormal | 1000000 | parallel-8 | 14.554 | 0.803 | 1.25 | 4.45 |
| lognormal | 1000000 | parallel-12 | 12.951 | 1.301 | 1.41 | 5.00 |
| exponential | 1000000 | std | 20.139 | 1.359 | 1.00 |  |
| exponential | 1000000 | sequential | 63.287 | 4.966 | 0.32 |  |
| exponential | 1000000 | parallel-1 | 63.303 | 2.926 | 0.32 | 1.00 |
| exponential | 1000000 | parallel-2 | 34.505 | 9.130 | 0.58 | 1.83 |
| exponential | 1000000 | parallel-4 | 22.622 | 3.607 | 0.89 | 2.80 |
| exponential | 1000000 | parallel-8 | 14.700 | 0.696 | 1.37 | 4.31 |
| exponential | 1000000 | parallel-12 | 13.061 | 1.628 | 1.54 | 4.85 |
| pareto | 1000000 | std | 4.410 | 0.301 | 1.00 |  |
| pareto | 1000000 | sequential | 49.135 | 1.312 | 0.09 |  |
| pareto | 1000000 | parallel-1 | 49.464 | 2.406 | 0.09 | 1.00 |
| pareto | 1000000 | parallel-2 | 26.904 | 1.353 | 0.16 | 1.84 |
| pareto | 1000000 | parallel-4 | 15.182 | 0.926 | 0.29 | 3.26 |
| pareto | 1000000 | parallel-8 | 13.606 | 0.652 | 0.32 | 3.64 |
| pareto | 1000000 | parallel-12 | 12.545 | 0.715 | 0.35 | 3.94 |
| zipf | 1000000 | std | 12.441 | 0.316 | 1.00 |  |
| zipf | 1000000 | sequential | 81.970 | 1.722 | 0.15 |  |
| zipf | 1000000 | parallel-1 | 80.938 | 2.073 | 0.15 | 1.00 |
| zipf | 1000000 | parallel-2 | 44.245 | 0.456 | 0.28 | 1.83 |
| zipf | 1000000 | parallel-4 | 23.809 | 0.514 | 0.52 | 3.40 |
| zipf | 1000000 | parallel-8 | 18.297 | 0.724 | 0.68 | 4.42 |
| zipf | 1000000 | parallel-12 | 17.062 | 0.969 | 0.73 | 4.74 |
| multimodal | 1000000 | std | 11.738 | 1.081 | 1.00 |  |
| multimodal | 1000000 | sequential | 88.531 | 2.008 | 0.13 |  |
| multimodal | 1000000 | parallel-1 | 90.117 | 2.353 | 0.13 | 1.00 |
| multimodal | 1000000 | parallel-2 | 49.015 | 1.105 | 0.24 | 1.84 |
| multimodal | 1000000 | parallel-4 | 26.495 | 0.577 | 0.44 | 3.40 |
| multimodal | 1000000 | parallel-8 | 20.245 | 1.187 | 0.58 | 4.45 |
| multimodal | 1000000 | parallel-12 | 18.529 | 1.059 | 0.63 | 4.86 |
| duplicates | 1000000 | std | 2.729 | 0.210 | 1.00 |  |
| duplicates | 1000000 | sequential | 62.165 | 3.127 | 0.04 |  |
| duplicates | 1000000 | parallel-1 | 63.603 | 3.404 | 0.04 | 1.00 |
| duplicates | 1000000 | parallel-2 | 33.653 | 0.812 | 0.08 | 1.89 |
| duplicates | 1000000 | parallel-4 | 19.834 | 2.155 | 0.14 | 3.21 |
| duplicates | 1000000 | parallel-8 | 15.262 | 1.336 | 0.18 | 4.17 |
| duplicates | 1000000 | parallel-12 | 14.584 | 1.386 | 0.19 | 4.36 |
| constant | 1000000 | std | 0.811 | 0.025 | 1.00 |  |
| constant | 1000000 | sequential | 3.093 | 0.048 | 0.26 |  |
| constant | 1000000 | parallel-1 | 2.969 | 0.101 | 0.27 | 1.00 |
| constant | 1000000 | parallel-2 | 1.593 | 0.030 | 0.51 | 1.86 |
| constant | 1000000 | parallel-4 | 0.973 | 0.067 | 0.83 | 3.05 |
| constant | 1000000 | parallel-8 | 0.880 | 0.053 | 0.92 | 3.37 |
| constant | 1000000 | parallel-12 | 0.897 | 0.040 | 0.90 | 3.31 |
| clusters | 1000000 | std | 7.763 | 0.187 | 1.00 |  |
| clusters | 1000000 | sequential | 77.750 | 1.125 | 0.10 |  |
| clusters | 1000000 | parallel-1 | 79.322 | 1.051 | 0.10 | 1.00 |
| clusters | 1000000 | parallel-2 | 42.226 | 1.000 | 0.18 | 1.88 |
| clusters | 1000000 | parallel-4 | 23.292 | 1.222 | 0.33 | 3.41 |
| clusters | 1000000 | parallel-8 | 17.561 | 0.955 | 0.44 | 4.52 |
| clusters | 1000000 | parallel-12 | 16.177 | 0.493 | 0.48 | 4.90 |
| sorted | 1000000 | std | 0.771 | 0.028 | 1.00 |  |
| sorted | 1000000 | sequential | 47.796 | 1.226 | 0.02 |  |
| sorted | 1000000 | parallel-1 | 47.613 | 1.142 | 0.02 | 1.00 |
| sorted | 1000000 | parallel-2 | 25.242 | 0.388 | 0.03 | 1.89 |
| sorted | 1000000 | parallel-4 | 13.731 | 0.598 | 0.06 | 3.47 |
| sorted | 1000000 | parallel-8 | 11.709 | 0.682 | 0.07 | 4.07 |
| sorted | 1000000 | parallel-12 | 10.920 | 0.313 | 0.07 | 4.36 |
| reverse | 1000000 | std | 1.513 | 0.043 | 1.00 |  |
| reverse | 1000000 | sequential | 47.726 | 0.840 | 0.03 |  |
| reverse | 1000000 | parallel-1 | 48.205 | 1.321 | 0.03 | 1.00 |
| reverse | 1000000 | parallel-2 | 25.247 | 0.408 | 0.06 | 1.91 |
| reverse | 1000000 | parallel-4 | 13.944 | 0.640 | 0.11 | 3.46 |
| reverse | 1000000 | parallel-8 | 11.872 | 0.990 | 0.13 | 4.06 |
| reverse | 1000000 | parallel-12 | 10.951 | 0.864 | 0.14 | 4.40 |
| uniform | 10000000 | std | 229.733 | 12.419 | 1.00 |  |
| uniform | 10000000 | sequential | 579.690 | 8.489 | 0.40 |  |
| uniform | 10000000 | parallel-1 | 559.954 | 6.560 | 0.41 | 1.00 |
| uniform | 10000000 | parallel-2 | 321.011 | 4.765 | 0.72 | 1.74 |
| uniform | 10000000 | parallel-4 | 188.602 | 2.672 | 1.22 | 2.97 |
| uniform | 10000000 | parallel-8 | 142.725 | 6.308 | 1.61 | 3.92 |
| uniform | 10000000 | parallel-12 | 136.179 | 1.725 | 1.69 | 4.11 |
| log-uniform | 10000000 | std | 229.393 | 3.859 | 1.00 |  |
| log-uniform | 10000000 | sequential | 557.720 | 13.633 | 0.41 |  |
| log-uniform | 10000000 | parallel-1 | 556.586 | 14.816 | 0.41 | 1.00 |
| log-uniform | 10000000 | parallel-2 | 315.321 | 6.889 | 0.73 | 1.77 |
| log-uniform | 10000000 | parallel-4 | 183.322 | 2.430 | 1.25 | 3.04 |
| log-uniform | 10000000 | parallel-8 | 143.112 | 5.958 | 1.60 | 3.89 |
| log-uniform | 10000000 | parallel-12 | 137.865 | 2.602 | 1.66 | 4.04 |
| normal | 10000000 | std | 228.719 | 7.356 | 1.00 |  |
| normal | 10000000 | sequential | 565.981 | 27.991 | 0.40 |  |
| normal | 10000000 | parallel-1 | 578.136 | 14.874 | 0.40 | 1.00 |
| normal | 10000000 | parallel-2 | 316.846 | 6.627 | 0.72 | 1.82 |
| normal | 10000000 | parallel-4 | 185.248 | 6.203 | 1.23 | 3.12 |
| normal | 10000000 | parallel-8 | 140.085 | 3.638 | 1.63 | 4.13 |
| normal | 10000000 | parallel-12 | 133.979 | 4.128 | 1.71 | 4.32 |
| lognormal | 10000000 | std | 179.325 | 5.156 | 1.00 |  |
| lognormal | 10000000 | sequential | 546.226 | 16.553 | 0.33 |  |
| lognormal | 10000000 | parallel-1 | 544.983 | 16.583 | 0.33 | 1.00 |
| lognormal | 10000000 | parallel-2 | 308.188 | 4.462 | 0.58 | 1.77 |
| lognormal | 10000000 | parallel-4 | 181.583 | 2.955 | 0.99 | 3.00 |
| lognormal | 10000000 | parallel-8 | 138.095 | 4.840 | 1.30 | 3.95 |
| lognormal | 10000000 | parallel-12 | 129.256 | 4.703 | 1.39 | 4.22 |
| exponential | 10000000 | std | 226.388 | 7.063 | 1.00 |  |
| exponential | 10000000 | sequential | 749.326 | 20.090 | 0.30 |  |
| exponential | 10000000 | parallel-1 | 784.240 | 11.806 | 0.29 | 1.00 |
| exponential | 10000000 | parallel-2 | 421.254 | 7.413 | 0.54 | 1.86 |
| exponential | 10000000 | parallel-4 | 239.353 | 3.402 | 0.95 | 3.28 |
| exponential | 10000000 | parallel-8 | 179.906 | 6.960 | 1.26 | 4.36 |
| exponential | 10000000 | parallel-12 | 163.927 | 6.358 | 1.38 | 4.78 |
| pareto | 10000000 | std | 55.565 | 1.189 | 1.00 |  |
| pareto | 10000000 | sequential | 474.206 | 10.476 | 0.12 |  |
| pareto | 10000000 | parallel-1 | 472.401 | 13.719 | 0.12 | 1.00 |
| pareto | 10000000 | parallel-2 | 269.678 | 3.193 | 0.21 | 1.75 |
| pareto | 10000000 | parallel-4 | 163.352 | 2.295 | 0.34 | 2.89 |
| pareto | 10000000 | parallel-8 | 126.910 | 4.518 | 0.44 | 3.72 |
| pareto | 10000000 | parallel-12 | 119.505 | 2.493 | 0.46 | 3.95 |
| zipf | 10000000 | std | 149.433 | 7.515 | 1.00 |  |
| zipf | 10000000 | sequential | 778.477 | 25.305 | 0.19 |  |
| zipf | 10000000 | parallel-1 | 765.153 | 12.325 | 0.20 | 1.00 |
| zipf | 10000000 | parallel-2 | 429.033 | 2.028 | 0.35 | 1.78 |
| zipf | 10000000 | parallel-4 | 247.491 | 3.943 | 0.60 | 3.09 |
| zipf | 10000000 | parallel-8 | 176.254 | 6.279 | 0.85 | 4.34 |
| zipf | 10000000 | parallel-12 | 161.634 | 5.441 | 0.92 | 4.73 |
| multimodal | 10000000 | std | 152.763 | 7.053 | 1.00 |  |
| multimodal | 10000000 | sequential | 857.785 | 18.505 | 0.18 |  |
| multimodal | 10000000 | parallel-1 | 884.908 | 17.523 | 0.17 | 1.00 |
| multimodal | 10000000 | parallel-2 | 488.815 | 10.093 | 0.31 | 1.81 |
| multimodal | 10000000 | parallel-4 | 274.142 | 5.857 | 0.56 | 3.23 |
| multimodal | 10000000 | parallel-8 | 190.308 | 1.770 | 0.80 | 4.65 |
| multimodal | 10000000 | parallel-12 | 166.979 | 10.109 | 0.91 | 5.30 |
| duplicates | 10000000 | std | 39.766 | 2.501 | 1.00 |  |
| duplicates | 10000000 | sequential | 605.763 | 20.008 | 0.07 |  |
| duplicates | 10000000 | parallel-1 | 600.908 | 9.669 | 0.07 | 1.00 |
| duplicates | 10000000 | parallel-2 | 357.980 | 9.323 | 0.11 | 1.68 |
| duplicates | 10000000 | parallel-4 | 218.141 | 12.653 | 0.18 | 2.75 |
| duplicates | 10000000 | parallel-8 | 154.103 | 3.203 | 0.26 | 3.90 |
| duplicates | 10000000 | parallel-12 | 134.962 | 1.435 | 0.29 | 4.45 |
| constant | 10000000 | std | 8.239 | 0.084 | 1.00 |  |
| constant | 10000000 | sequential | 30.454 | 0.206 | 0.27 |  |
| constant | 10000000 | parallel-1 | 29.636 | 0.650 | 0.28 | 1.00 |
| constant | 10000000 | parallel-2 | 14.658 | 0.405 | 0.56 | 2.02 |
| constant | 10000000 | parallel-4 | 7.793 | 0.250 | 1.06 | 3.80 |
| constant | 10000000 | parallel-8 | 5.624 | 0.871 | 1.46 | 5.27 |
| constant | 10000000 | parallel-12 | 5.279 | 0.172 | 1.56 | 5.61 |
| clusters | 10000000 | std | 103.819 | 5.615 | 1.00 |  |
| clusters | 10000000 | sequential | 790.277 | 11.035 | 0.13 |  |
| clusters | 10000000 | parallel-1 | 762.033 | 11.406 | 0.14 | 1.00 |
| clusters | 10000000 | parallel-2 | 421.628 | 7.409 | 0.25 | 1.81 |
| clusters | 10000000 | parallel-4 | 243.132 | 7.855 | 0.43 | 3.13 |
| clusters | 10000000 | parallel-8 | 167.971 | 4.688 | 0.62 | 4.54 |
| clusters | 10000000 | parallel-12 | 152.608 | 2.560 | 0.68 | 4.99 |
| sorted | 10000000 | std | 8.168 | 0.040 | 1.00 |  |
| sorted | 10000000 | sequential | 437.210 | 5.810 | 0.02 |  |
| sorted | 10000000 | parallel-1 | 425.825 | 10.272 | 0.02 | 1.00 |
| sorted | 10000000 | parallel-2 | 249.856 | 6.938 | 0.03 | 1.70 |
| sorted | 10000000 | parallel-4 | 145.819 | 4.489 | 0.06 | 2.92 |
| sorted | 10000000 | parallel-8 | 116.044 | 5.974 | 0.07 | 3.67 |
| sorted | 10000000 | parallel-12 | 106.466 | 2.455 | 0.08 | 4.00 |
| reverse | 10000000 | std | 18.315 | 0.158 | 1.00 |  |
| reverse | 10000000 | sequential | 435.199 | 9.608 | 0.04 |  |
| reverse | 10000000 | parallel-1 | 439.409 | 4.290 | 0.04 | 1.00 |
| reverse | 10000000 | parallel-2 | 249.218 | 4.884 | 0.07 | 1.76 |
| reverse | 10000000 | parallel-4 | 150.240 | 6.181 | 0.12 | 2.92 |
| reverse | 10000000 | parallel-8 | 116.851 | 1.662 | 0.16 | 3.76 |
| reverse | 10000000 | parallel-12 | 115.953 | 3.068 | 0.16 | 3.79 |
| uniform | 100000000 | all | NOT RUN | | | |
| log-uniform | 100000000 | all | NOT RUN | | | |
| normal | 100000000 | all | NOT RUN | | | |
| lognormal | 100000000 | all | NOT RUN | | | |
| exponential | 100000000 | all | NOT RUN | | | |
| pareto | 100000000 | all | NOT RUN | | | |
| zipf | 100000000 | all | NOT RUN | | | |
| multimodal | 100000000 | all | NOT RUN | | | |
| duplicates | 100000000 | all | NOT RUN | | | |
| constant | 100000000 | all | NOT RUN | | | |
| clusters | 100000000 | all | NOT RUN | | | |
| sorted | 100000000 | all | NOT RUN | | | |
| reverse | 100000000 | all | NOT RUN | | | |
