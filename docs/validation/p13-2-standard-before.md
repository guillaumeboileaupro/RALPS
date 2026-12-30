| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over 1 worker |
|---|---:|---|---:|---:|---:|---:|
| uniform | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| uniform | 1000 | sequential | 0.012 | 0.001 | 0.76 |  |
| uniform | 1000 | parallel-1 | 0.022 | 0.002 | 0.41 | 1.00 |
| uniform | 1000 | parallel-2 | 0.023 | 0.002 | 0.41 | 0.99 |
| uniform | 1000 | parallel-4 | 0.025 | 0.034 | 0.37 | 0.89 |
| uniform | 1000 | parallel-8 | 0.023 | 0.003 | 0.40 | 0.98 |
| uniform | 1000 | parallel-12 | 0.035 | 0.001 | 0.27 | 0.64 |
| log-uniform | 1000 | std | 0.009 | 0.001 | 1.00 |  |
| log-uniform | 1000 | sequential | 0.012 | 0.006 | 0.74 |  |
| log-uniform | 1000 | parallel-1 | 0.019 | 0.001 | 0.46 | 1.00 |
| log-uniform | 1000 | parallel-2 | 0.020 | 0.001 | 0.44 | 0.96 |
| log-uniform | 1000 | parallel-4 | 0.031 | 0.001 | 0.28 | 0.62 |
| log-uniform | 1000 | parallel-8 | 0.031 | 0.002 | 0.28 | 0.62 |
| log-uniform | 1000 | parallel-12 | 0.022 | 0.004 | 0.40 | 0.87 |
| normal | 1000 | std | 0.018 | 0.001 | 1.00 |  |
| normal | 1000 | sequential | 0.022 | 0.002 | 0.79 |  |
| normal | 1000 | parallel-1 | 0.021 | 0.001 | 0.84 | 1.00 |
| normal | 1000 | parallel-2 | 0.021 | 0.000 | 0.83 | 0.99 |
| normal | 1000 | parallel-4 | 0.022 | 0.003 | 0.78 | 0.93 |
| normal | 1000 | parallel-8 | 0.022 | 0.001 | 0.80 | 0.95 |
| normal | 1000 | parallel-12 | 0.022 | 0.001 | 0.79 | 0.95 |
| lognormal | 1000 | std | 0.009 | 0.002 | 1.00 |  |
| lognormal | 1000 | sequential | 0.012 | 0.000 | 0.75 |  |
| lognormal | 1000 | parallel-1 | 0.019 | 0.001 | 0.47 | 1.00 |
| lognormal | 1000 | parallel-2 | 0.020 | 0.001 | 0.45 | 0.95 |
| lognormal | 1000 | parallel-4 | 0.020 | 0.001 | 0.44 | 0.92 |
| lognormal | 1000 | parallel-8 | 0.031 | 0.001 | 0.29 | 0.61 |
| lognormal | 1000 | parallel-12 | 0.021 | 0.003 | 0.42 | 0.88 |
| exponential | 1000 | std | 0.009 | 0.001 | 1.00 |  |
| exponential | 1000 | sequential | 0.012 | 0.000 | 0.79 |  |
| exponential | 1000 | parallel-1 | 0.019 | 0.001 | 0.49 | 1.00 |
| exponential | 1000 | parallel-2 | 0.021 | 0.002 | 0.45 | 0.92 |
| exponential | 1000 | parallel-4 | 0.037 | 0.011 | 0.25 | 0.50 |
| exponential | 1000 | parallel-8 | 0.027 | 0.010 | 0.34 | 0.69 |
| exponential | 1000 | parallel-12 | 0.022 | 0.001 | 0.43 | 0.86 |
| pareto | 1000 | std | 0.005 | 0.000 | 1.00 |  |
| pareto | 1000 | sequential | 0.008 | 0.000 | 0.62 |  |
| pareto | 1000 | parallel-1 | 0.015 | 0.001 | 0.33 | 1.00 |
| pareto | 1000 | parallel-2 | 0.016 | 0.007 | 0.29 | 0.88 |
| pareto | 1000 | parallel-4 | 0.022 | 0.008 | 0.21 | 0.65 |
| pareto | 1000 | parallel-8 | 0.025 | 0.001 | 0.19 | 0.58 |
| pareto | 1000 | parallel-12 | 0.019 | 0.004 | 0.25 | 0.78 |
| zipf | 1000 | std | 0.015 | 0.006 | 1.00 |  |
| zipf | 1000 | sequential | 0.019 | 0.006 | 0.76 |  |
| zipf | 1000 | parallel-1 | 0.020 | 0.006 | 0.72 | 1.00 |
| zipf | 1000 | parallel-2 | 0.021 | 0.001 | 0.70 | 0.98 |
| zipf | 1000 | parallel-4 | 0.032 | 0.003 | 0.46 | 0.64 |
| zipf | 1000 | parallel-8 | 0.025 | 0.009 | 0.58 | 0.80 |
| zipf | 1000 | parallel-12 | 0.032 | 0.003 | 0.46 | 0.64 |
| multimodal | 1000 | std | 0.009 | 0.006 | 1.00 |  |
| multimodal | 1000 | sequential | 0.012 | 0.008 | 0.70 |  |
| multimodal | 1000 | parallel-1 | 0.030 | 0.001 | 0.28 | 1.00 |
| multimodal | 1000 | parallel-2 | 0.020 | 0.002 | 0.42 | 1.48 |
| multimodal | 1000 | parallel-4 | 0.021 | 0.000 | 0.41 | 1.45 |
| multimodal | 1000 | parallel-8 | 0.021 | 0.002 | 0.40 | 1.43 |
| multimodal | 1000 | parallel-12 | 0.022 | 0.009 | 0.40 | 1.40 |
| duplicates | 1000 | std | 0.003 | 0.000 | 1.00 |  |
| duplicates | 1000 | sequential | 0.006 | 0.001 | 0.53 |  |
| duplicates | 1000 | parallel-1 | 0.014 | 0.001 | 0.22 | 1.00 |
| duplicates | 1000 | parallel-2 | 0.022 | 0.006 | 0.14 | 0.64 |
| duplicates | 1000 | parallel-4 | 0.022 | 0.003 | 0.14 | 0.63 |
| duplicates | 1000 | parallel-8 | 0.023 | 0.002 | 0.13 | 0.60 |
| duplicates | 1000 | parallel-12 | 0.022 | 0.005 | 0.14 | 0.63 |
| constant | 1000 | std | 0.001 | 0.000 | 1.00 |  |
| constant | 1000 | sequential | 0.005 | 0.001 | 0.18 |  |
| constant | 1000 | parallel-1 | 0.014 | 0.002 | 0.06 | 1.00 |
| constant | 1000 | parallel-2 | 0.017 | 0.010 | 0.05 | 0.83 |
| constant | 1000 | parallel-4 | 0.015 | 0.003 | 0.06 | 0.96 |
| constant | 1000 | parallel-8 | 0.019 | 0.002 | 0.05 | 0.78 |
| constant | 1000 | parallel-12 | 0.018 | 0.003 | 0.05 | 0.81 |
| clusters | 1000 | std | 0.008 | 0.000 | 1.00 |  |
| clusters | 1000 | sequential | 0.013 | 0.001 | 0.61 |  |
| clusters | 1000 | parallel-1 | 0.017 | 0.006 | 0.47 | 1.00 |
| clusters | 1000 | parallel-2 | 0.017 | 0.001 | 0.47 | 1.00 |
| clusters | 1000 | parallel-4 | 0.022 | 0.007 | 0.36 | 0.77 |
| clusters | 1000 | parallel-8 | 0.018 | 0.002 | 0.45 | 0.95 |
| clusters | 1000 | parallel-12 | 0.023 | 0.006 | 0.35 | 0.74 |
| sorted | 1000 | std | 0.001 | 0.000 | 1.00 |  |
| sorted | 1000 | sequential | 0.003 | 0.002 | 0.24 |  |
| sorted | 1000 | parallel-1 | 0.013 | 0.004 | 0.06 | 1.00 |
| sorted | 1000 | parallel-2 | 0.015 | 0.005 | 0.05 | 0.86 |
| sorted | 1000 | parallel-4 | 0.015 | 0.003 | 0.05 | 0.87 |
| sorted | 1000 | parallel-8 | 0.016 | 0.004 | 0.05 | 0.83 |
| sorted | 1000 | parallel-12 | 0.015 | 0.003 | 0.06 | 0.89 |
| reverse | 1000 | std | 0.001 | 0.000 | 1.00 |  |
| reverse | 1000 | sequential | 0.006 | 0.002 | 0.19 |  |
| reverse | 1000 | parallel-1 | 0.012 | 0.002 | 0.09 | 1.00 |
| reverse | 1000 | parallel-2 | 0.014 | 0.003 | 0.08 | 0.83 |
| reverse | 1000 | parallel-4 | 0.017 | 0.002 | 0.07 | 0.71 |
| reverse | 1000 | parallel-8 | 0.017 | 0.004 | 0.06 | 0.70 |
| reverse | 1000 | parallel-12 | 0.017 | 0.003 | 0.06 | 0.70 |
| uniform | 10000 | std | 0.212 | 0.040 | 1.00 |  |
| uniform | 10000 | sequential | 0.778 | 0.215 | 0.27 |  |
| uniform | 10000 | parallel-1 | 0.687 | 0.274 | 0.31 | 1.00 |
| uniform | 10000 | parallel-2 | 0.528 | 0.214 | 0.40 | 1.30 |
| uniform | 10000 | parallel-4 | 0.669 | 0.029 | 0.32 | 1.03 |
| uniform | 10000 | parallel-8 | 0.656 | 0.020 | 0.32 | 1.05 |
| uniform | 10000 | parallel-12 | 0.510 | 0.015 | 0.42 | 1.35 |
| log-uniform | 10000 | std | 0.223 | 0.052 | 1.00 |  |
| log-uniform | 10000 | sequential | 0.832 | 0.157 | 0.27 |  |
| log-uniform | 10000 | parallel-1 | 0.732 | 0.238 | 0.30 | 1.00 |
| log-uniform | 10000 | parallel-2 | 0.640 | 0.220 | 0.35 | 1.14 |
| log-uniform | 10000 | parallel-4 | 0.552 | 0.117 | 0.40 | 1.33 |
| log-uniform | 10000 | parallel-8 | 0.628 | 0.217 | 0.36 | 1.17 |
| log-uniform | 10000 | parallel-12 | 0.678 | 0.225 | 0.33 | 1.08 |
| normal | 10000 | std | 0.142 | 0.033 | 1.00 |  |
| normal | 10000 | sequential | 0.541 | 0.057 | 0.26 |  |
| normal | 10000 | parallel-1 | 0.854 | 0.314 | 0.17 | 1.00 |
| normal | 10000 | parallel-2 | 0.585 | 0.071 | 0.24 | 1.46 |
| normal | 10000 | parallel-4 | 0.689 | 0.224 | 0.21 | 1.24 |
| normal | 10000 | parallel-8 | 0.543 | 0.175 | 0.26 | 1.57 |
| normal | 10000 | parallel-12 | 0.688 | 0.135 | 0.21 | 1.24 |
| lognormal | 10000 | std | 0.192 | 0.070 | 1.00 |  |
| lognormal | 10000 | sequential | 0.778 | 0.209 | 0.25 |  |
| lognormal | 10000 | parallel-1 | 0.875 | 0.035 | 0.22 | 1.00 |
| lognormal | 10000 | parallel-2 | 0.536 | 0.300 | 0.36 | 1.63 |
| lognormal | 10000 | parallel-4 | 0.663 | 0.195 | 0.29 | 1.32 |
| lognormal | 10000 | parallel-8 | 0.744 | 0.302 | 0.26 | 1.18 |
| lognormal | 10000 | parallel-12 | 0.766 | 0.205 | 0.25 | 1.14 |
| exponential | 10000 | std | 0.157 | 0.018 | 1.00 |  |
| exponential | 10000 | sequential | 0.514 | 0.020 | 0.30 |  |
| exponential | 10000 | parallel-1 | 0.569 | 0.022 | 0.28 | 1.00 |
| exponential | 10000 | parallel-2 | 0.668 | 0.257 | 0.23 | 0.85 |
| exponential | 10000 | parallel-4 | 0.483 | 0.024 | 0.32 | 1.18 |
| exponential | 10000 | parallel-8 | 0.503 | 0.021 | 0.31 | 1.13 |
| exponential | 10000 | parallel-12 | 0.537 | 0.037 | 0.29 | 1.06 |
| pareto | 10000 | std | 0.062 | 0.009 | 1.00 |  |
| pareto | 10000 | sequential | 1.034 | 0.115 | 0.06 |  |
| pareto | 10000 | parallel-1 | 0.676 | 0.041 | 0.09 | 1.00 |
| pareto | 10000 | parallel-2 | 0.670 | 0.047 | 0.09 | 1.01 |
| pareto | 10000 | parallel-4 | 0.763 | 0.174 | 0.08 | 0.89 |
| pareto | 10000 | parallel-8 | 0.696 | 0.086 | 0.09 | 0.97 |
| pareto | 10000 | parallel-12 | 0.767 | 0.092 | 0.08 | 0.88 |
| zipf | 10000 | std | 0.138 | 0.062 | 1.00 |  |
| zipf | 10000 | sequential | 1.213 | 0.469 | 0.11 |  |
| zipf | 10000 | parallel-1 | 1.444 | 0.409 | 0.10 | 1.00 |
| zipf | 10000 | parallel-2 | 1.134 | 0.388 | 0.12 | 1.27 |
| zipf | 10000 | parallel-4 | 1.064 | 0.189 | 0.13 | 1.36 |
| zipf | 10000 | parallel-8 | 1.041 | 0.203 | 0.13 | 1.39 |
| zipf | 10000 | parallel-12 | 1.064 | 0.272 | 0.13 | 1.36 |
| multimodal | 10000 | std | 0.124 | 0.002 | 1.00 |  |
| multimodal | 10000 | sequential | 1.126 | 0.015 | 0.11 |  |
| multimodal | 10000 | parallel-1 | 1.207 | 0.059 | 0.10 | 1.00 |
| multimodal | 10000 | parallel-2 | 1.179 | 0.067 | 0.11 | 1.02 |
| multimodal | 10000 | parallel-4 | 1.118 | 0.049 | 0.11 | 1.08 |
| multimodal | 10000 | parallel-8 | 1.143 | 0.318 | 0.11 | 1.06 |
| multimodal | 10000 | parallel-12 | 1.106 | 0.013 | 0.11 | 1.09 |
| duplicates | 10000 | std | 0.023 | 0.001 | 1.00 |  |
| duplicates | 10000 | sequential | 0.821 | 0.033 | 0.03 |  |
| duplicates | 10000 | parallel-1 | 0.873 | 0.066 | 0.03 | 1.00 |
| duplicates | 10000 | parallel-2 | 1.103 | 0.325 | 0.02 | 0.79 |
| duplicates | 10000 | parallel-4 | 0.889 | 0.044 | 0.03 | 0.98 |
| duplicates | 10000 | parallel-8 | 0.874 | 0.031 | 0.03 | 1.00 |
| duplicates | 10000 | parallel-12 | 0.915 | 0.051 | 0.03 | 0.95 |
| constant | 10000 | std | 0.004 | 0.000 | 1.00 |  |
| constant | 10000 | sequential | 0.027 | 0.001 | 0.16 |  |
| constant | 10000 | parallel-1 | 0.034 | 0.001 | 0.12 | 1.00 |
| constant | 10000 | parallel-2 | 0.045 | 0.001 | 0.09 | 0.76 |
| constant | 10000 | parallel-4 | 0.036 | 0.001 | 0.12 | 0.96 |
| constant | 10000 | parallel-8 | 0.036 | 0.001 | 0.12 | 0.96 |
| constant | 10000 | parallel-12 | 0.035 | 0.001 | 0.12 | 0.97 |
| clusters | 10000 | std | 0.082 | 0.033 | 1.00 |  |
| clusters | 10000 | sequential | 1.217 | 0.365 | 0.07 |  |
| clusters | 10000 | parallel-1 | 1.030 | 0.161 | 0.08 | 1.00 |
| clusters | 10000 | parallel-2 | 1.081 | 0.182 | 0.08 | 0.95 |
| clusters | 10000 | parallel-4 | 1.031 | 0.137 | 0.08 | 1.00 |
| clusters | 10000 | parallel-8 | 1.125 | 0.221 | 0.07 | 0.91 |
| clusters | 10000 | parallel-12 | 1.145 | 0.182 | 0.07 | 0.90 |
| sorted | 10000 | std | 0.004 | 0.002 | 1.00 |  |
| sorted | 10000 | sequential | 0.415 | 0.041 | 0.01 |  |
| sorted | 10000 | parallel-1 | 0.428 | 0.019 | 0.01 | 1.00 |
| sorted | 10000 | parallel-2 | 0.419 | 0.242 | 0.01 | 1.02 |
| sorted | 10000 | parallel-4 | 0.409 | 0.019 | 0.01 | 1.05 |
| sorted | 10000 | parallel-8 | 0.412 | 0.021 | 0.01 | 1.04 |
| sorted | 10000 | parallel-12 | 0.425 | 0.044 | 0.01 | 1.01 |
| reverse | 10000 | std | 0.011 | 0.003 | 1.00 |  |
| reverse | 10000 | sequential | 0.548 | 0.259 | 0.02 |  |
| reverse | 10000 | parallel-1 | 0.453 | 0.019 | 0.02 | 1.00 |
| reverse | 10000 | parallel-2 | 0.437 | 0.007 | 0.02 | 1.04 |
| reverse | 10000 | parallel-4 | 0.433 | 0.043 | 0.02 | 1.05 |
| reverse | 10000 | parallel-8 | 0.427 | 0.010 | 0.02 | 1.06 |
| reverse | 10000 | parallel-12 | 0.441 | 0.019 | 0.02 | 1.03 |
| uniform | 100000 | std | 2.257 | 0.648 | 1.00 |  |
| uniform | 100000 | sequential | 4.532 | 2.293 | 0.50 |  |
| uniform | 100000 | parallel-1 | 4.697 | 1.604 | 0.48 | 1.00 |
| uniform | 100000 | parallel-2 | 2.960 | 0.277 | 0.76 | 1.59 |
| uniform | 100000 | parallel-4 | 3.053 | 0.878 | 0.74 | 1.54 |
| uniform | 100000 | parallel-8 | 2.495 | 0.261 | 0.90 | 1.88 |
| uniform | 100000 | parallel-12 | 2.575 | 1.181 | 0.88 | 1.82 |
| log-uniform | 100000 | std | 1.727 | 0.381 | 1.00 |  |
| log-uniform | 100000 | sequential | 5.040 | 3.315 | 0.34 |  |
| log-uniform | 100000 | parallel-1 | 4.776 | 0.869 | 0.36 | 1.00 |
| log-uniform | 100000 | parallel-2 | 2.954 | 0.293 | 0.58 | 1.62 |
| log-uniform | 100000 | parallel-4 | 2.671 | 0.517 | 0.65 | 1.79 |
| log-uniform | 100000 | parallel-8 | 2.474 | 0.411 | 0.70 | 1.93 |
| log-uniform | 100000 | parallel-12 | 2.495 | 0.687 | 0.69 | 1.91 |
| normal | 100000 | std | 1.687 | 0.049 | 1.00 |  |
| normal | 100000 | sequential | 4.442 | 1.237 | 0.38 |  |
| normal | 100000 | parallel-1 | 4.629 | 0.197 | 0.36 | 1.00 |
| normal | 100000 | parallel-2 | 2.965 | 0.924 | 0.57 | 1.56 |
| normal | 100000 | parallel-4 | 2.606 | 0.243 | 0.65 | 1.78 |
| normal | 100000 | parallel-8 | 2.544 | 0.277 | 0.66 | 1.82 |
| normal | 100000 | parallel-12 | 2.452 | 0.172 | 0.69 | 1.89 |
| lognormal | 100000 | std | 2.379 | 1.086 | 1.00 |  |
| lognormal | 100000 | sequential | 6.356 | 2.233 | 0.37 |  |
| lognormal | 100000 | parallel-1 | 4.671 | 1.288 | 0.51 | 1.00 |
| lognormal | 100000 | parallel-2 | 2.999 | 1.258 | 0.79 | 1.56 |
| lognormal | 100000 | parallel-4 | 2.682 | 0.113 | 0.89 | 1.74 |
| lognormal | 100000 | parallel-8 | 2.490 | 0.180 | 0.96 | 1.88 |
| lognormal | 100000 | parallel-12 | 2.413 | 0.096 | 0.99 | 1.94 |
| exponential | 100000 | std | 1.915 | 0.439 | 1.00 |  |
| exponential | 100000 | sequential | 4.800 | 1.325 | 0.40 |  |
| exponential | 100000 | parallel-1 | 5.471 | 1.774 | 0.35 | 1.00 |
| exponential | 100000 | parallel-2 | 3.895 | 2.640 | 0.49 | 1.40 |
| exponential | 100000 | parallel-4 | 3.774 | 3.097 | 0.51 | 1.45 |
| exponential | 100000 | parallel-8 | 3.020 | 0.580 | 0.63 | 1.81 |
| exponential | 100000 | parallel-12 | 2.681 | 0.557 | 0.71 | 2.04 |
| pareto | 100000 | std | 0.432 | 0.027 | 1.00 |  |
| pareto | 100000 | sequential | 5.122 | 0.256 | 0.08 |  |
| pareto | 100000 | parallel-1 | 7.380 | 3.988 | 0.06 | 1.00 |
| pareto | 100000 | parallel-2 | 5.278 | 1.386 | 0.08 | 1.40 |
| pareto | 100000 | parallel-4 | 3.637 | 0.528 | 0.12 | 2.03 |
| pareto | 100000 | parallel-8 | 3.637 | 0.185 | 0.12 | 2.03 |
| pareto | 100000 | parallel-12 | 3.869 | 1.574 | 0.11 | 1.91 |
| zipf | 100000 | std | 1.272 | 0.102 | 1.00 |  |
| zipf | 100000 | sequential | 7.774 | 0.821 | 0.16 |  |
| zipf | 100000 | parallel-1 | 7.949 | 1.685 | 0.16 | 1.00 |
| zipf | 100000 | parallel-2 | 5.264 | 0.259 | 0.24 | 1.51 |
| zipf | 100000 | parallel-4 | 5.173 | 0.707 | 0.25 | 1.54 |
| zipf | 100000 | parallel-8 | 4.990 | 0.956 | 0.25 | 1.59 |
| zipf | 100000 | parallel-12 | 4.910 | 1.312 | 0.26 | 1.62 |
| multimodal | 100000 | std | 1.196 | 0.510 | 1.00 |  |
| multimodal | 100000 | sequential | 12.870 | 6.247 | 0.09 |  |
| multimodal | 100000 | parallel-1 | 9.099 | 1.511 | 0.13 | 1.00 |
| multimodal | 100000 | parallel-2 | 6.142 | 0.558 | 0.19 | 1.48 |
| multimodal | 100000 | parallel-4 | 5.746 | 0.265 | 0.21 | 1.58 |
| multimodal | 100000 | parallel-8 | 5.932 | 0.308 | 0.20 | 1.53 |
| multimodal | 100000 | parallel-12 | 5.792 | 0.823 | 0.21 | 1.57 |
| duplicates | 100000 | std | 0.279 | 0.031 | 1.00 |  |
| duplicates | 100000 | sequential | 6.735 | 0.884 | 0.04 |  |
| duplicates | 100000 | parallel-1 | 6.837 | 2.251 | 0.04 | 1.00 |
| duplicates | 100000 | parallel-2 | 4.895 | 0.925 | 0.06 | 1.40 |
| duplicates | 100000 | parallel-4 | 4.921 | 0.900 | 0.06 | 1.39 |
| duplicates | 100000 | parallel-8 | 5.397 | 2.100 | 0.05 | 1.27 |
| duplicates | 100000 | parallel-12 | 5.061 | 0.592 | 0.06 | 1.35 |
| constant | 100000 | std | 0.067 | 0.013 | 1.00 |  |
| constant | 100000 | sequential | 0.283 | 0.005 | 0.24 |  |
| constant | 100000 | parallel-1 | 0.343 | 0.032 | 0.19 | 1.00 |
| constant | 100000 | parallel-2 | 0.255 | 0.032 | 0.26 | 1.35 |
| constant | 100000 | parallel-4 | 0.234 | 0.012 | 0.29 | 1.46 |
| constant | 100000 | parallel-8 | 0.213 | 0.039 | 0.31 | 1.61 |
| constant | 100000 | parallel-12 | 0.300 | 0.039 | 0.22 | 1.14 |
| clusters | 100000 | std | 0.773 | 0.479 | 1.00 |  |
| clusters | 100000 | sequential | 10.219 | 3.792 | 0.08 |  |
| clusters | 100000 | parallel-1 | 8.286 | 2.494 | 0.09 | 1.00 |
| clusters | 100000 | parallel-2 | 5.478 | 0.281 | 0.14 | 1.51 |
| clusters | 100000 | parallel-4 | 5.517 | 1.998 | 0.14 | 1.50 |
| clusters | 100000 | parallel-8 | 5.340 | 1.119 | 0.14 | 1.55 |
| clusters | 100000 | parallel-12 | 5.431 | 1.166 | 0.14 | 1.53 |
| sorted | 100000 | std | 0.073 | 0.009 | 1.00 |  |
| sorted | 100000 | sequential | 3.355 | 1.072 | 0.02 |  |
| sorted | 100000 | parallel-1 | 3.332 | 1.597 | 0.02 | 1.00 |
| sorted | 100000 | parallel-2 | 2.263 | 0.610 | 0.03 | 1.47 |
| sorted | 100000 | parallel-4 | 2.208 | 0.138 | 0.03 | 1.51 |
| sorted | 100000 | parallel-8 | 2.181 | 0.272 | 0.03 | 1.53 |
| sorted | 100000 | parallel-12 | 2.197 | 0.424 | 0.03 | 1.52 |
| reverse | 100000 | std | 0.100 | 0.058 | 1.00 |  |
| reverse | 100000 | sequential | 3.103 | 0.356 | 0.03 |  |
| reverse | 100000 | parallel-1 | 3.404 | 2.941 | 0.03 | 1.00 |
| reverse | 100000 | parallel-2 | 2.845 | 0.191 | 0.04 | 1.20 |
| reverse | 100000 | parallel-4 | 2.149 | 0.555 | 0.05 | 1.58 |
| reverse | 100000 | parallel-8 | 2.047 | 0.220 | 0.05 | 1.66 |
| reverse | 100000 | parallel-12 | 2.222 | 1.024 | 0.05 | 1.53 |
| uniform | 200000 | std | 3.599 | 0.373 | 1.00 |  |
| uniform | 200000 | sequential | 11.043 | 1.964 | 0.33 |  |
| uniform | 200000 | parallel-1 | 11.181 | 4.396 | 0.32 | 1.00 |
| uniform | 200000 | parallel-2 | 6.628 | 0.661 | 0.54 | 1.69 |
| uniform | 200000 | parallel-4 | 4.670 | 1.411 | 0.77 | 2.39 |
| uniform | 200000 | parallel-8 | 3.877 | 0.837 | 0.93 | 2.88 |
| uniform | 200000 | parallel-12 | 4.707 | 1.580 | 0.76 | 2.38 |
| log-uniform | 200000 | std | 3.636 | 0.412 | 1.00 |  |
| log-uniform | 200000 | sequential | 10.440 | 2.272 | 0.35 |  |
| log-uniform | 200000 | parallel-1 | 10.461 | 3.680 | 0.35 | 1.00 |
| log-uniform | 200000 | parallel-2 | 6.380 | 2.652 | 0.57 | 1.64 |
| log-uniform | 200000 | parallel-4 | 4.639 | 2.993 | 0.78 | 2.26 |
| log-uniform | 200000 | parallel-8 | 4.255 | 0.666 | 0.85 | 2.46 |
| log-uniform | 200000 | parallel-12 | 4.253 | 0.818 | 0.85 | 2.46 |
| normal | 200000 | std | 3.603 | 0.120 | 1.00 |  |
| normal | 200000 | sequential | 12.363 | 2.163 | 0.29 |  |
| normal | 200000 | parallel-1 | 13.203 | 1.346 | 0.27 | 1.00 |
| normal | 200000 | parallel-2 | 7.634 | 1.339 | 0.47 | 1.73 |
| normal | 200000 | parallel-4 | 5.274 | 1.367 | 0.68 | 2.50 |
| normal | 200000 | parallel-8 | 4.344 | 0.880 | 0.83 | 3.04 |
| normal | 200000 | parallel-12 | 4.770 | 0.507 | 0.76 | 2.77 |
| lognormal | 200000 | std | 3.646 | 1.054 | 1.00 |  |
| lognormal | 200000 | sequential | 10.976 | 1.155 | 0.33 |  |
| lognormal | 200000 | parallel-1 | 11.220 | 2.878 | 0.32 | 1.00 |
| lognormal | 200000 | parallel-2 | 7.654 | 0.719 | 0.48 | 1.47 |
| lognormal | 200000 | parallel-4 | 5.078 | 0.438 | 0.72 | 2.21 |
| lognormal | 200000 | parallel-8 | 4.664 | 0.475 | 0.78 | 2.41 |
| lognormal | 200000 | parallel-12 | 4.640 | 0.389 | 0.79 | 2.42 |
| exponential | 200000 | std | 5.960 | 3.947 | 1.00 |  |
| exponential | 200000 | sequential | 13.218 | 1.261 | 0.45 |  |
| exponential | 200000 | parallel-1 | 13.410 | 3.655 | 0.44 | 1.00 |
| exponential | 200000 | parallel-2 | 7.765 | 0.532 | 0.77 | 1.73 |
| exponential | 200000 | parallel-4 | 5.797 | 0.502 | 1.03 | 2.31 |
| exponential | 200000 | parallel-8 | 5.628 | 1.326 | 1.06 | 2.38 |
| exponential | 200000 | parallel-12 | 5.516 | 1.801 | 1.08 | 2.43 |
| pareto | 200000 | std | 0.878 | 1.423 | 1.00 |  |
| pareto | 200000 | sequential | 11.627 | 4.848 | 0.08 |  |
| pareto | 200000 | parallel-1 | 10.595 | 0.569 | 0.08 | 1.00 |
| pareto | 200000 | parallel-2 | 7.698 | 2.928 | 0.11 | 1.38 |
| pareto | 200000 | parallel-4 | 6.109 | 1.992 | 0.14 | 1.73 |
| pareto | 200000 | parallel-8 | 6.120 | 3.135 | 0.14 | 1.73 |
| pareto | 200000 | parallel-12 | 6.231 | 3.620 | 0.14 | 1.70 |
| zipf | 200000 | std | 2.664 | 0.562 | 1.00 |  |
| zipf | 200000 | sequential | 20.046 | 2.001 | 0.13 |  |
| zipf | 200000 | parallel-1 | 22.195 | 5.531 | 0.12 | 1.00 |
| zipf | 200000 | parallel-2 | 14.519 | 3.782 | 0.18 | 1.53 |
| zipf | 200000 | parallel-4 | 7.323 | 0.737 | 0.36 | 3.03 |
| zipf | 200000 | parallel-8 | 8.349 | 1.519 | 0.32 | 2.66 |
| zipf | 200000 | parallel-12 | 9.178 | 0.582 | 0.29 | 2.42 |
| multimodal | 200000 | std | 2.440 | 0.177 | 1.00 |  |
| multimodal | 200000 | sequential | 17.811 | 3.330 | 0.14 |  |
| multimodal | 200000 | parallel-1 | 17.913 | 2.585 | 0.14 | 1.00 |
| multimodal | 200000 | parallel-2 | 11.919 | 6.404 | 0.20 | 1.50 |
| multimodal | 200000 | parallel-4 | 7.992 | 0.975 | 0.31 | 2.24 |
| multimodal | 200000 | parallel-8 | 8.415 | 0.852 | 0.29 | 2.13 |
| multimodal | 200000 | parallel-12 | 9.439 | 3.523 | 0.26 | 1.90 |
| duplicates | 200000 | std | 0.555 | 0.037 | 1.00 |  |
| duplicates | 200000 | sequential | 15.471 | 1.727 | 0.04 |  |
| duplicates | 200000 | parallel-1 | 14.321 | 3.652 | 0.04 | 1.00 |
| duplicates | 200000 | parallel-2 | 9.944 | 3.504 | 0.06 | 1.44 |
| duplicates | 200000 | parallel-4 | 7.485 | 1.438 | 0.07 | 1.91 |
| duplicates | 200000 | parallel-8 | 7.449 | 1.353 | 0.07 | 1.92 |
| duplicates | 200000 | parallel-12 | 7.858 | 3.334 | 0.07 | 1.82 |
| constant | 200000 | std | 0.140 | 0.029 | 1.00 |  |
| constant | 200000 | sequential | 0.575 | 0.037 | 0.24 |  |
| constant | 200000 | parallel-1 | 0.681 | 0.055 | 0.21 | 1.00 |
| constant | 200000 | parallel-2 | 0.478 | 0.070 | 0.29 | 1.43 |
| constant | 200000 | parallel-4 | 0.344 | 0.097 | 0.41 | 1.98 |
| constant | 200000 | parallel-8 | 0.440 | 0.210 | 0.32 | 1.55 |
| constant | 200000 | parallel-12 | 0.352 | 0.072 | 0.40 | 1.94 |
| clusters | 200000 | std | 1.556 | 0.085 | 1.00 |  |
| clusters | 200000 | sequential | 17.995 | 1.175 | 0.09 |  |
| clusters | 200000 | parallel-1 | 18.436 | 4.325 | 0.08 | 1.00 |
| clusters | 200000 | parallel-2 | 12.139 | 2.057 | 0.13 | 1.52 |
| clusters | 200000 | parallel-4 | 8.131 | 3.817 | 0.19 | 2.27 |
| clusters | 200000 | parallel-8 | 8.292 | 1.366 | 0.19 | 2.22 |
| clusters | 200000 | parallel-12 | 8.584 | 0.738 | 0.18 | 2.15 |
| sorted | 200000 | std | 0.155 | 0.032 | 1.00 |  |
| sorted | 200000 | sequential | 8.370 | 0.271 | 0.02 |  |
| sorted | 200000 | parallel-1 | 8.623 | 0.526 | 0.02 | 1.00 |
| sorted | 200000 | parallel-2 | 5.489 | 0.616 | 0.03 | 1.57 |
| sorted | 200000 | parallel-4 | 4.122 | 0.979 | 0.04 | 2.09 |
| sorted | 200000 | parallel-8 | 4.220 | 1.983 | 0.04 | 2.04 |
| sorted | 200000 | parallel-12 | 4.154 | 1.640 | 0.04 | 2.08 |
| reverse | 200000 | std | 0.237 | 0.060 | 1.00 |  |
| reverse | 200000 | sequential | 8.580 | 1.660 | 0.03 |  |
| reverse | 200000 | parallel-1 | 8.716 | 0.638 | 0.03 | 1.00 |
| reverse | 200000 | parallel-2 | 5.637 | 0.247 | 0.04 | 1.55 |
| reverse | 200000 | parallel-4 | 4.364 | 2.010 | 0.05 | 2.00 |
| reverse | 200000 | parallel-8 | 3.941 | 0.869 | 0.06 | 2.21 |
| reverse | 200000 | parallel-12 | 4.000 | 0.854 | 0.06 | 2.18 |
| uniform | 300000 | std | 5.747 | 3.182 | 1.00 |  |
| uniform | 300000 | sequential | 22.862 | 2.272 | 0.25 |  |
| uniform | 300000 | parallel-1 | 23.265 | 4.158 | 0.25 | 1.00 |
| uniform | 300000 | parallel-2 | 12.554 | 5.594 | 0.46 | 1.85 |
| uniform | 300000 | parallel-4 | 8.523 | 1.778 | 0.67 | 2.73 |
| uniform | 300000 | parallel-8 | 7.269 | 0.516 | 0.79 | 3.20 |
| uniform | 300000 | parallel-12 | 7.159 | 0.830 | 0.80 | 3.25 |
| log-uniform | 300000 | std | 5.559 | 2.452 | 1.00 |  |
| log-uniform | 300000 | sequential | 24.160 | 4.934 | 0.23 |  |
| log-uniform | 300000 | parallel-1 | 23.689 | 2.669 | 0.23 | 1.00 |
| log-uniform | 300000 | parallel-2 | 13.545 | 5.366 | 0.41 | 1.75 |
| log-uniform | 300000 | parallel-4 | 8.127 | 0.634 | 0.68 | 2.91 |
| log-uniform | 300000 | parallel-8 | 8.554 | 2.787 | 0.65 | 2.77 |
| log-uniform | 300000 | parallel-12 | 7.459 | 2.549 | 0.75 | 3.18 |
| normal | 300000 | std | 5.527 | 0.287 | 1.00 |  |
| normal | 300000 | sequential | 21.684 | 1.086 | 0.25 |  |
| normal | 300000 | parallel-1 | 22.480 | 7.260 | 0.25 | 1.00 |
| normal | 300000 | parallel-2 | 12.372 | 3.925 | 0.45 | 1.82 |
| normal | 300000 | parallel-4 | 7.546 | 0.415 | 0.73 | 2.98 |
| normal | 300000 | parallel-8 | 6.762 | 0.456 | 0.82 | 3.32 |
| normal | 300000 | parallel-12 | 6.988 | 1.923 | 0.79 | 3.22 |
| lognormal | 300000 | std | 5.428 | 0.398 | 1.00 |  |
| lognormal | 300000 | sequential | 22.916 | 8.225 | 0.24 |  |
| lognormal | 300000 | parallel-1 | 20.238 | 1.718 | 0.27 | 1.00 |
| lognormal | 300000 | parallel-2 | 11.404 | 1.383 | 0.48 | 1.77 |
| lognormal | 300000 | parallel-4 | 7.796 | 2.812 | 0.70 | 2.60 |
| lognormal | 300000 | parallel-8 | 6.399 | 0.111 | 0.85 | 3.16 |
| lognormal | 300000 | parallel-12 | 6.398 | 0.296 | 0.85 | 3.16 |
| exponential | 300000 | std | 5.357 | 0.341 | 1.00 |  |
| exponential | 300000 | sequential | 21.514 | 1.463 | 0.25 |  |
| exponential | 300000 | parallel-1 | 21.617 | 2.503 | 0.25 | 1.00 |
| exponential | 300000 | parallel-2 | 13.326 | 2.230 | 0.40 | 1.62 |
| exponential | 300000 | parallel-4 | 8.365 | 0.911 | 0.64 | 2.58 |
| exponential | 300000 | parallel-8 | 6.912 | 2.627 | 0.78 | 3.13 |
| exponential | 300000 | parallel-12 | 6.683 | 0.473 | 0.80 | 3.23 |
| pareto | 300000 | std | 1.177 | 0.094 | 1.00 |  |
| pareto | 300000 | sequential | 14.971 | 2.257 | 0.08 |  |
| pareto | 300000 | parallel-1 | 15.065 | 1.995 | 0.08 | 1.00 |
| pareto | 300000 | parallel-2 | 9.298 | 7.331 | 0.13 | 1.62 |
| pareto | 300000 | parallel-4 | 6.632 | 1.070 | 0.18 | 2.27 |
| pareto | 300000 | parallel-8 | 6.344 | 0.678 | 0.19 | 2.37 |
| pareto | 300000 | parallel-12 | 6.629 | 2.617 | 0.18 | 2.27 |
| zipf | 300000 | std | 3.963 | 2.234 | 1.00 |  |
| zipf | 300000 | sequential | 28.073 | 7.438 | 0.14 |  |
| zipf | 300000 | parallel-1 | 30.642 | 5.946 | 0.13 | 1.00 |
| zipf | 300000 | parallel-2 | 15.560 | 1.457 | 0.25 | 1.97 |
| zipf | 300000 | parallel-4 | 10.820 | 1.741 | 0.37 | 2.83 |
| zipf | 300000 | parallel-8 | 9.519 | 1.384 | 0.42 | 3.22 |
| zipf | 300000 | parallel-12 | 9.556 | 1.581 | 0.41 | 3.21 |
| multimodal | 300000 | std | 3.578 | 0.310 | 1.00 |  |
| multimodal | 300000 | sequential | 28.670 | 4.091 | 0.12 |  |
| multimodal | 300000 | parallel-1 | 29.358 | 2.444 | 0.12 | 1.00 |
| multimodal | 300000 | parallel-2 | 17.723 | 3.594 | 0.20 | 1.66 |
| multimodal | 300000 | parallel-4 | 10.694 | 2.024 | 0.33 | 2.75 |
| multimodal | 300000 | parallel-8 | 8.810 | 0.844 | 0.41 | 3.33 |
| multimodal | 300000 | parallel-12 | 8.538 | 1.614 | 0.42 | 3.44 |
| duplicates | 300000 | std | 0.877 | 0.169 | 1.00 |  |
| duplicates | 300000 | sequential | 20.579 | 4.019 | 0.04 |  |
| duplicates | 300000 | parallel-1 | 22.149 | 5.565 | 0.04 | 1.00 |
| duplicates | 300000 | parallel-2 | 15.850 | 2.108 | 0.06 | 1.40 |
| duplicates | 300000 | parallel-4 | 8.651 | 1.113 | 0.10 | 2.56 |
| duplicates | 300000 | parallel-8 | 9.010 | 1.318 | 0.10 | 2.46 |
| duplicates | 300000 | parallel-12 | 8.551 | 3.336 | 0.10 | 2.59 |
| constant | 300000 | std | 0.226 | 0.034 | 1.00 |  |
| constant | 300000 | sequential | 0.918 | 0.405 | 0.25 |  |
| constant | 300000 | parallel-1 | 0.953 | 0.070 | 0.24 | 1.00 |
| constant | 300000 | parallel-2 | 0.640 | 0.289 | 0.35 | 1.49 |
| constant | 300000 | parallel-4 | 0.475 | 0.058 | 0.48 | 2.01 |
| constant | 300000 | parallel-8 | 0.481 | 0.077 | 0.47 | 1.98 |
| constant | 300000 | parallel-12 | 0.474 | 0.063 | 0.48 | 2.01 |
| clusters | 300000 | std | 2.311 | 0.593 | 1.00 |  |
| clusters | 300000 | sequential | 30.222 | 2.542 | 0.08 |  |
| clusters | 300000 | parallel-1 | 26.643 | 1.683 | 0.09 | 1.00 |
| clusters | 300000 | parallel-2 | 14.943 | 0.880 | 0.15 | 1.78 |
| clusters | 300000 | parallel-4 | 11.888 | 3.214 | 0.19 | 2.24 |
| clusters | 300000 | parallel-8 | 9.067 | 1.963 | 0.25 | 2.94 |
| clusters | 300000 | parallel-12 | 9.982 | 2.354 | 0.23 | 2.67 |
| sorted | 300000 | std | 0.201 | 0.017 | 1.00 |  |
| sorted | 300000 | sequential | 17.736 | 1.694 | 0.01 |  |
| sorted | 300000 | parallel-1 | 18.605 | 1.739 | 0.01 | 1.00 |
| sorted | 300000 | parallel-2 | 9.974 | 2.795 | 0.02 | 1.87 |
| sorted | 300000 | parallel-4 | 6.955 | 0.422 | 0.03 | 2.67 |
| sorted | 300000 | parallel-8 | 5.869 | 0.473 | 0.03 | 3.17 |
| sorted | 300000 | parallel-12 | 6.198 | 0.259 | 0.03 | 3.00 |
| reverse | 300000 | std | 0.428 | 0.157 | 1.00 |  |
| reverse | 300000 | sequential | 18.892 | 6.275 | 0.02 |  |
| reverse | 300000 | parallel-1 | 19.080 | 4.033 | 0.02 | 1.00 |
| reverse | 300000 | parallel-2 | 10.302 | 0.361 | 0.04 | 1.85 |
| reverse | 300000 | parallel-4 | 7.739 | 2.257 | 0.06 | 2.47 |
| reverse | 300000 | parallel-8 | 6.522 | 0.579 | 0.07 | 2.93 |
| reverse | 300000 | parallel-12 | 6.551 | 3.020 | 0.07 | 2.91 |
| uniform | 500000 | std | 10.495 | 1.549 | 1.00 |  |
| uniform | 500000 | sequential | 35.798 | 6.002 | 0.29 |  |
| uniform | 500000 | parallel-1 | 35.430 | 6.087 | 0.30 | 1.00 |
| uniform | 500000 | parallel-2 | 20.983 | 7.410 | 0.50 | 1.69 |
| uniform | 500000 | parallel-4 | 12.283 | 3.747 | 0.85 | 2.88 |
| uniform | 500000 | parallel-8 | 8.434 | 2.916 | 1.24 | 4.20 |
| uniform | 500000 | parallel-12 | 8.063 | 2.142 | 1.30 | 4.39 |
| log-uniform | 500000 | std | 9.934 | 3.761 | 1.00 |  |
| log-uniform | 500000 | sequential | 33.177 | 2.847 | 0.30 |  |
| log-uniform | 500000 | parallel-1 | 34.405 | 6.000 | 0.29 | 1.00 |
| log-uniform | 500000 | parallel-2 | 21.698 | 9.526 | 0.46 | 1.59 |
| log-uniform | 500000 | parallel-4 | 11.670 | 3.808 | 0.85 | 2.95 |
| log-uniform | 500000 | parallel-8 | 8.790 | 2.428 | 1.13 | 3.91 |
| log-uniform | 500000 | parallel-12 | 8.427 | 1.750 | 1.18 | 4.08 |
| normal | 500000 | std | 9.886 | 2.801 | 1.00 |  |
| normal | 500000 | sequential | 35.138 | 5.398 | 0.28 |  |
| normal | 500000 | parallel-1 | 36.772 | 7.871 | 0.27 | 1.00 |
| normal | 500000 | parallel-2 | 20.273 | 3.591 | 0.49 | 1.81 |
| normal | 500000 | parallel-4 | 13.574 | 2.122 | 0.73 | 2.71 |
| normal | 500000 | parallel-8 | 8.651 | 1.934 | 1.14 | 4.25 |
| normal | 500000 | parallel-12 | 8.467 | 0.769 | 1.17 | 4.34 |
| lognormal | 500000 | std | 9.233 | 0.266 | 1.00 |  |
| lognormal | 500000 | sequential | 37.899 | 7.046 | 0.24 |  |
| lognormal | 500000 | parallel-1 | 40.798 | 9.024 | 0.23 | 1.00 |
| lognormal | 500000 | parallel-2 | 19.243 | 0.911 | 0.48 | 2.12 |
| lognormal | 500000 | parallel-4 | 11.198 | 1.917 | 0.82 | 3.64 |
| lognormal | 500000 | parallel-8 | 8.630 | 0.486 | 1.07 | 4.73 |
| lognormal | 500000 | parallel-12 | 8.539 | 0.494 | 1.08 | 4.78 |
| exponential | 500000 | std | 9.726 | 1.198 | 1.00 |  |
| exponential | 500000 | sequential | 38.031 | 9.069 | 0.26 |  |
| exponential | 500000 | parallel-1 | 36.947 | 4.537 | 0.26 | 1.00 |
| exponential | 500000 | parallel-2 | 19.696 | 4.697 | 0.49 | 1.88 |
| exponential | 500000 | parallel-4 | 12.659 | 3.865 | 0.77 | 2.92 |
| exponential | 500000 | parallel-8 | 8.794 | 2.067 | 1.11 | 4.20 |
| exponential | 500000 | parallel-12 | 8.248 | 1.306 | 1.18 | 4.48 |
| pareto | 500000 | std | 2.039 | 0.231 | 1.00 |  |
| pareto | 500000 | sequential | 26.448 | 10.225 | 0.08 |  |
| pareto | 500000 | parallel-1 | 24.305 | 11.291 | 0.08 | 1.00 |
| pareto | 500000 | parallel-2 | 13.074 | 0.722 | 0.16 | 1.86 |
| pareto | 500000 | parallel-4 | 10.361 | 1.311 | 0.20 | 2.35 |
| pareto | 500000 | parallel-8 | 7.061 | 1.133 | 0.29 | 3.44 |
| pareto | 500000 | parallel-12 | 6.840 | 0.608 | 0.30 | 3.55 |
| zipf | 500000 | std | 6.831 | 6.242 | 1.00 |  |
| zipf | 500000 | sequential | 43.793 | 8.031 | 0.16 |  |
| zipf | 500000 | parallel-1 | 47.222 | 12.402 | 0.14 | 1.00 |
| zipf | 500000 | parallel-2 | 29.477 | 10.639 | 0.23 | 1.60 |
| zipf | 500000 | parallel-4 | 14.410 | 3.618 | 0.47 | 3.28 |
| zipf | 500000 | parallel-8 | 10.097 | 0.889 | 0.68 | 4.68 |
| zipf | 500000 | parallel-12 | 11.966 | 4.752 | 0.57 | 3.95 |
| multimodal | 500000 | std | 10.423 | 8.563 | 1.00 |  |
| multimodal | 500000 | sequential | 51.585 | 10.125 | 0.20 |  |
| multimodal | 500000 | parallel-1 | 47.659 | 11.739 | 0.22 | 1.00 |
| multimodal | 500000 | parallel-2 | 25.444 | 9.631 | 0.41 | 1.87 |
| multimodal | 500000 | parallel-4 | 18.103 | 3.338 | 0.58 | 2.63 |
| multimodal | 500000 | parallel-8 | 10.329 | 3.293 | 1.01 | 4.61 |
| multimodal | 500000 | parallel-12 | 11.198 | 5.371 | 0.93 | 4.26 |
| duplicates | 500000 | std | 1.438 | 0.205 | 1.00 |  |
| duplicates | 500000 | sequential | 37.790 | 9.063 | 0.04 |  |
| duplicates | 500000 | parallel-1 | 37.562 | 6.070 | 0.04 | 1.00 |
| duplicates | 500000 | parallel-2 | 19.555 | 3.751 | 0.07 | 1.92 |
| duplicates | 500000 | parallel-4 | 15.083 | 2.077 | 0.10 | 2.49 |
| duplicates | 500000 | parallel-8 | 9.331 | 1.752 | 0.15 | 4.03 |
| duplicates | 500000 | parallel-12 | 9.243 | 1.128 | 0.16 | 4.06 |
| constant | 500000 | std | 0.374 | 0.065 | 1.00 |  |
| constant | 500000 | sequential | 1.559 | 0.056 | 0.24 |  |
| constant | 500000 | parallel-1 | 1.660 | 0.040 | 0.23 | 1.00 |
| constant | 500000 | parallel-2 | 0.917 | 0.022 | 0.41 | 1.81 |
| constant | 500000 | parallel-4 | 0.772 | 0.227 | 0.48 | 2.15 |
| constant | 500000 | parallel-8 | 0.514 | 0.057 | 0.73 | 3.23 |
| constant | 500000 | parallel-12 | 0.523 | 0.029 | 0.72 | 3.18 |
| clusters | 500000 | std | 3.918 | 0.121 | 1.00 |  |
| clusters | 500000 | sequential | 42.944 | 5.170 | 0.09 |  |
| clusters | 500000 | parallel-1 | 44.131 | 2.403 | 0.09 | 1.00 |
| clusters | 500000 | parallel-2 | 22.880 | 3.730 | 0.17 | 1.93 |
| clusters | 500000 | parallel-4 | 16.537 | 1.188 | 0.24 | 2.67 |
| clusters | 500000 | parallel-8 | 9.733 | 0.370 | 0.40 | 4.53 |
| clusters | 500000 | parallel-12 | 9.769 | 0.475 | 0.40 | 4.52 |
| sorted | 500000 | std | 0.340 | 0.027 | 1.00 |  |
| sorted | 500000 | sequential | 26.498 | 1.878 | 0.01 |  |
| sorted | 500000 | parallel-1 | 26.945 | 1.264 | 0.01 | 1.00 |
| sorted | 500000 | parallel-2 | 14.275 | 1.466 | 0.02 | 1.89 |
| sorted | 500000 | parallel-4 | 8.132 | 0.799 | 0.04 | 3.31 |
| sorted | 500000 | parallel-8 | 6.883 | 0.418 | 0.05 | 3.91 |
| sorted | 500000 | parallel-12 | 6.854 | 0.406 | 0.05 | 3.93 |
| reverse | 500000 | std | 0.652 | 0.083 | 1.00 |  |
| reverse | 500000 | sequential | 27.020 | 2.900 | 0.02 |  |
| reverse | 500000 | parallel-1 | 27.453 | 3.309 | 0.02 | 1.00 |
| reverse | 500000 | parallel-2 | 15.398 | 3.418 | 0.04 | 1.78 |
| reverse | 500000 | parallel-4 | 10.688 | 3.054 | 0.06 | 2.57 |
| reverse | 500000 | parallel-8 | 7.196 | 0.366 | 0.09 | 3.82 |
| reverse | 500000 | parallel-12 | 6.712 | 0.423 | 0.10 | 4.09 |
| uniform | 700000 | std | 13.413 | 5.302 | 1.00 |  |
| uniform | 700000 | sequential | 48.963 | 4.478 | 0.27 |  |
| uniform | 700000 | parallel-1 | 46.973 | 4.771 | 0.29 | 1.00 |
| uniform | 700000 | parallel-2 | 25.004 | 0.715 | 0.54 | 1.88 |
| uniform | 700000 | parallel-4 | 15.306 | 1.536 | 0.88 | 3.07 |
| uniform | 700000 | parallel-8 | 11.119 | 0.645 | 1.21 | 4.22 |
| uniform | 700000 | parallel-12 | 9.789 | 1.807 | 1.37 | 4.80 |
| log-uniform | 700000 | std | 13.374 | 1.167 | 1.00 |  |
| log-uniform | 700000 | sequential | 46.421 | 4.316 | 0.29 |  |
| log-uniform | 700000 | parallel-1 | 47.853 | 2.752 | 0.28 | 1.00 |
| log-uniform | 700000 | parallel-2 | 23.921 | 3.758 | 0.56 | 2.00 |
| log-uniform | 700000 | parallel-4 | 16.537 | 2.813 | 0.81 | 2.89 |
| log-uniform | 700000 | parallel-8 | 11.130 | 0.427 | 1.20 | 4.30 |
| log-uniform | 700000 | parallel-12 | 9.627 | 1.897 | 1.39 | 4.97 |
| normal | 700000 | std | 13.342 | 0.927 | 1.00 |  |
| normal | 700000 | sequential | 47.170 | 4.776 | 0.28 |  |
| normal | 700000 | parallel-1 | 48.661 | 5.317 | 0.27 | 1.00 |
| normal | 700000 | parallel-2 | 24.153 | 1.093 | 0.55 | 2.01 |
| normal | 700000 | parallel-4 | 16.210 | 2.205 | 0.82 | 3.00 |
| normal | 700000 | parallel-8 | 10.459 | 1.264 | 1.28 | 4.65 |
| normal | 700000 | parallel-12 | 10.007 | 2.294 | 1.33 | 4.86 |
| lognormal | 700000 | std | 12.748 | 4.084 | 1.00 |  |
| lognormal | 700000 | sequential | 45.827 | 3.287 | 0.28 |  |
| lognormal | 700000 | parallel-1 | 46.263 | 4.799 | 0.28 | 1.00 |
| lognormal | 700000 | parallel-2 | 24.357 | 2.913 | 0.52 | 1.90 |
| lognormal | 700000 | parallel-4 | 14.540 | 2.584 | 0.88 | 3.18 |
| lognormal | 700000 | parallel-8 | 10.227 | 0.672 | 1.25 | 4.52 |
| lognormal | 700000 | parallel-12 | 9.353 | 1.345 | 1.36 | 4.95 |
| exponential | 700000 | std | 13.142 | 0.204 | 1.00 |  |
| exponential | 700000 | sequential | 44.912 | 3.515 | 0.29 |  |
| exponential | 700000 | parallel-1 | 47.856 | 3.822 | 0.27 | 1.00 |
| exponential | 700000 | parallel-2 | 25.232 | 8.395 | 0.52 | 1.90 |
| exponential | 700000 | parallel-4 | 13.574 | 2.125 | 0.97 | 3.53 |
| exponential | 700000 | parallel-8 | 10.826 | 0.378 | 1.21 | 4.42 |
| exponential | 700000 | parallel-12 | 9.433 | 1.375 | 1.39 | 5.07 |
| pareto | 700000 | std | 3.080 | 0.983 | 1.00 |  |
| pareto | 700000 | sequential | 38.208 | 8.645 | 0.08 |  |
| pareto | 700000 | parallel-1 | 39.212 | 6.991 | 0.08 | 1.00 |
| pareto | 700000 | parallel-2 | 19.615 | 4.146 | 0.16 | 2.00 |
| pareto | 700000 | parallel-4 | 12.324 | 1.590 | 0.25 | 3.18 |
| pareto | 700000 | parallel-8 | 10.985 | 3.241 | 0.28 | 3.57 |
| pareto | 700000 | parallel-12 | 7.985 | 2.683 | 0.39 | 4.91 |
| zipf | 700000 | std | 9.039 | 0.514 | 1.00 |  |
| zipf | 700000 | sequential | 69.166 | 3.376 | 0.13 |  |
| zipf | 700000 | parallel-1 | 65.560 | 3.062 | 0.14 | 1.00 |
| zipf | 700000 | parallel-2 | 34.822 | 4.192 | 0.26 | 1.88 |
| zipf | 700000 | parallel-4 | 19.208 | 0.982 | 0.47 | 3.41 |
| zipf | 700000 | parallel-8 | 14.277 | 1.071 | 0.63 | 4.59 |
| zipf | 700000 | parallel-12 | 12.118 | 2.333 | 0.75 | 5.41 |
| multimodal | 700000 | std | 8.298 | 0.154 | 1.00 |  |
| multimodal | 700000 | sequential | 64.260 | 4.134 | 0.13 |  |
| multimodal | 700000 | parallel-1 | 63.345 | 2.818 | 0.13 | 1.00 |
| multimodal | 700000 | parallel-2 | 35.304 | 4.837 | 0.24 | 1.79 |
| multimodal | 700000 | parallel-4 | 21.797 | 3.863 | 0.38 | 2.91 |
| multimodal | 700000 | parallel-8 | 14.548 | 0.710 | 0.57 | 4.35 |
| multimodal | 700000 | parallel-12 | 11.689 | 2.031 | 0.71 | 5.42 |
| duplicates | 700000 | std | 2.031 | 0.423 | 1.00 |  |
| duplicates | 700000 | sequential | 48.370 | 8.599 | 0.04 |  |
| duplicates | 700000 | parallel-1 | 48.016 | 7.372 | 0.04 | 1.00 |
| duplicates | 700000 | parallel-2 | 25.460 | 1.530 | 0.08 | 1.89 |
| duplicates | 700000 | parallel-4 | 20.503 | 3.841 | 0.10 | 2.34 |
| duplicates | 700000 | parallel-8 | 12.906 | 1.783 | 0.16 | 3.72 |
| duplicates | 700000 | parallel-12 | 10.265 | 4.037 | 0.20 | 4.68 |
| constant | 700000 | std | 0.481 | 0.179 | 1.00 |  |
| constant | 700000 | sequential | 2.137 | 0.042 | 0.23 |  |
| constant | 700000 | parallel-1 | 2.255 | 0.052 | 0.21 | 1.00 |
| constant | 700000 | parallel-2 | 1.360 | 0.096 | 0.35 | 1.66 |
| constant | 700000 | parallel-4 | 0.787 | 0.065 | 0.61 | 2.86 |
| constant | 700000 | parallel-8 | 0.722 | 0.081 | 0.67 | 3.12 |
| constant | 700000 | parallel-12 | 0.540 | 0.045 | 0.89 | 4.18 |
| clusters | 700000 | std | 5.577 | 0.176 | 1.00 |  |
| clusters | 700000 | sequential | 61.359 | 3.214 | 0.09 |  |
| clusters | 700000 | parallel-1 | 62.957 | 1.933 | 0.09 | 1.00 |
| clusters | 700000 | parallel-2 | 32.619 | 6.569 | 0.17 | 1.93 |
| clusters | 700000 | parallel-4 | 19.834 | 6.165 | 0.28 | 3.17 |
| clusters | 700000 | parallel-8 | 14.127 | 3.026 | 0.39 | 4.46 |
| clusters | 700000 | parallel-12 | 10.553 | 0.783 | 0.53 | 5.97 |
| sorted | 700000 | std | 0.468 | 0.080 | 1.00 |  |
| sorted | 700000 | sequential | 35.646 | 1.728 | 0.01 |  |
| sorted | 700000 | parallel-1 | 35.892 | 1.736 | 0.01 | 1.00 |
| sorted | 700000 | parallel-2 | 19.222 | 0.682 | 0.02 | 1.87 |
| sorted | 700000 | parallel-4 | 11.583 | 1.668 | 0.04 | 3.10 |
| sorted | 700000 | parallel-8 | 10.076 | 2.456 | 0.05 | 3.56 |
| sorted | 700000 | parallel-12 | 7.912 | 0.974 | 0.06 | 4.54 |
| reverse | 700000 | std | 0.965 | 0.067 | 1.00 |  |
| reverse | 700000 | sequential | 38.972 | 4.612 | 0.02 |  |
| reverse | 700000 | parallel-1 | 36.010 | 2.967 | 0.03 | 1.00 |
| reverse | 700000 | parallel-2 | 20.270 | 4.288 | 0.05 | 1.78 |
| reverse | 700000 | parallel-4 | 11.036 | 0.183 | 0.09 | 3.26 |
| reverse | 700000 | parallel-8 | 9.039 | 0.826 | 0.11 | 3.98 |
| reverse | 700000 | parallel-12 | 8.390 | 0.751 | 0.11 | 4.29 |
| uniform | 1000000 | std | 19.788 | 3.769 | 1.00 |  |
| uniform | 1000000 | sequential | 66.364 | 3.864 | 0.30 |  |
| uniform | 1000000 | parallel-1 | 67.629 | 5.728 | 0.29 | 1.00 |
| uniform | 1000000 | parallel-2 | 33.765 | 3.083 | 0.59 | 2.00 |
| uniform | 1000000 | parallel-4 | 18.476 | 0.625 | 1.07 | 3.66 |
| uniform | 1000000 | parallel-8 | 15.721 | 0.947 | 1.26 | 4.30 |
| uniform | 1000000 | parallel-12 | 14.443 | 1.248 | 1.37 | 4.68 |
| log-uniform | 1000000 | std | 21.106 | 3.587 | 1.00 |  |
| log-uniform | 1000000 | sequential | 67.623 | 3.375 | 0.31 |  |
| log-uniform | 1000000 | parallel-1 | 67.258 | 6.047 | 0.31 | 1.00 |
| log-uniform | 1000000 | parallel-2 | 36.489 | 4.091 | 0.58 | 1.84 |
| log-uniform | 1000000 | parallel-4 | 20.955 | 5.428 | 1.01 | 3.21 |
| log-uniform | 1000000 | parallel-8 | 15.770 | 1.106 | 1.34 | 4.27 |
| log-uniform | 1000000 | parallel-12 | 14.746 | 0.428 | 1.43 | 4.56 |
| normal | 1000000 | std | 19.640 | 0.578 | 1.00 |  |
| normal | 1000000 | sequential | 63.362 | 5.894 | 0.31 |  |
| normal | 1000000 | parallel-1 | 68.676 | 4.382 | 0.29 | 1.00 |
| normal | 1000000 | parallel-2 | 34.534 | 2.924 | 0.57 | 1.99 |
| normal | 1000000 | parallel-4 | 24.870 | 8.230 | 0.79 | 2.76 |
| normal | 1000000 | parallel-8 | 14.858 | 0.787 | 1.32 | 4.62 |
| normal | 1000000 | parallel-12 | 14.577 | 1.618 | 1.35 | 4.71 |
| lognormal | 1000000 | std | 18.192 | 5.011 | 1.00 |  |
| lognormal | 1000000 | sequential | 64.521 | 2.637 | 0.28 |  |
| lognormal | 1000000 | parallel-1 | 67.337 | 7.168 | 0.27 | 1.00 |
| lognormal | 1000000 | parallel-2 | 34.037 | 5.859 | 0.53 | 1.98 |
| lognormal | 1000000 | parallel-4 | 19.366 | 2.762 | 0.94 | 3.48 |
| lognormal | 1000000 | parallel-8 | 14.971 | 1.022 | 1.22 | 4.50 |
| lognormal | 1000000 | parallel-12 | 13.821 | 0.703 | 1.32 | 4.87 |
| exponential | 1000000 | std | 19.525 | 0.498 | 1.00 |  |
| exponential | 1000000 | sequential | 69.119 | 6.929 | 0.28 |  |
| exponential | 1000000 | parallel-1 | 67.912 | 7.995 | 0.29 | 1.00 |
| exponential | 1000000 | parallel-2 | 33.692 | 0.731 | 0.58 | 2.02 |
| exponential | 1000000 | parallel-4 | 18.834 | 4.473 | 1.04 | 3.61 |
| exponential | 1000000 | parallel-8 | 14.676 | 0.933 | 1.33 | 4.63 |
| exponential | 1000000 | parallel-12 | 13.828 | 0.813 | 1.41 | 4.91 |
| pareto | 1000000 | std | 4.333 | 0.138 | 1.00 |  |
| pareto | 1000000 | sequential | 50.429 | 4.826 | 0.09 |  |
| pareto | 1000000 | parallel-1 | 56.038 | 5.482 | 0.08 | 1.00 |
| pareto | 1000000 | parallel-2 | 27.602 | 1.708 | 0.16 | 2.03 |
| pareto | 1000000 | parallel-4 | 15.408 | 2.134 | 0.28 | 3.64 |
| pareto | 1000000 | parallel-8 | 13.874 | 1.346 | 0.31 | 4.04 |
| pareto | 1000000 | parallel-12 | 13.866 | 0.700 | 0.31 | 4.04 |
| zipf | 1000000 | std | 12.830 | 0.562 | 1.00 |  |
| zipf | 1000000 | sequential | 91.546 | 4.556 | 0.14 |  |
| zipf | 1000000 | parallel-1 | 95.557 | 9.619 | 0.13 | 1.00 |
| zipf | 1000000 | parallel-2 | 47.521 | 3.364 | 0.27 | 2.01 |
| zipf | 1000000 | parallel-4 | 25.888 | 5.375 | 0.50 | 3.69 |
| zipf | 1000000 | parallel-8 | 23.057 | 6.137 | 0.56 | 4.14 |
| zipf | 1000000 | parallel-12 | 19.544 | 2.289 | 0.66 | 4.89 |
| multimodal | 1000000 | std | 12.008 | 2.209 | 1.00 |  |
| multimodal | 1000000 | sequential | 101.943 | 9.795 | 0.12 |  |
| multimodal | 1000000 | parallel-1 | 100.740 | 14.938 | 0.12 | 1.00 |
| multimodal | 1000000 | parallel-2 | 55.170 | 6.892 | 0.22 | 1.83 |
| multimodal | 1000000 | parallel-4 | 35.574 | 8.787 | 0.34 | 2.83 |
| multimodal | 1000000 | parallel-8 | 21.087 | 4.286 | 0.57 | 4.78 |
| multimodal | 1000000 | parallel-12 | 20.757 | 3.817 | 0.58 | 4.85 |
| duplicates | 1000000 | std | 3.112 | 0.715 | 1.00 |  |
| duplicates | 1000000 | sequential | 68.709 | 4.602 | 0.05 |  |
| duplicates | 1000000 | parallel-1 | 70.977 | 2.889 | 0.04 | 1.00 |
| duplicates | 1000000 | parallel-2 | 41.925 | 4.415 | 0.07 | 1.69 |
| duplicates | 1000000 | parallel-4 | 23.069 | 4.996 | 0.13 | 3.08 |
| duplicates | 1000000 | parallel-8 | 17.691 | 4.227 | 0.18 | 4.01 |
| duplicates | 1000000 | parallel-12 | 19.154 | 3.918 | 0.16 | 3.71 |
| constant | 1000000 | std | 0.695 | 0.032 | 1.00 |  |
| constant | 1000000 | sequential | 3.193 | 0.372 | 0.22 |  |
| constant | 1000000 | parallel-1 | 3.243 | 0.036 | 0.21 | 1.00 |
| constant | 1000000 | parallel-2 | 1.754 | 0.055 | 0.40 | 1.85 |
| constant | 1000000 | parallel-4 | 1.048 | 0.057 | 0.66 | 3.09 |
| constant | 1000000 | parallel-8 | 0.977 | 0.150 | 0.71 | 3.32 |
| constant | 1000000 | parallel-12 | 0.875 | 0.109 | 0.79 | 3.71 |
| clusters | 1000000 | std | 7.962 | 0.310 | 1.00 |  |
| clusters | 1000000 | sequential | 90.370 | 6.104 | 0.09 |  |
| clusters | 1000000 | parallel-1 | 86.716 | 2.930 | 0.09 | 1.00 |
| clusters | 1000000 | parallel-2 | 45.700 | 4.242 | 0.17 | 1.90 |
| clusters | 1000000 | parallel-4 | 23.761 | 5.680 | 0.34 | 3.65 |
| clusters | 1000000 | parallel-8 | 21.624 | 6.648 | 0.37 | 4.01 |
| clusters | 1000000 | parallel-12 | 17.198 | 1.406 | 0.46 | 5.04 |
| sorted | 1000000 | std | 0.648 | 0.070 | 1.00 |  |
| sorted | 1000000 | sequential | 48.408 | 3.168 | 0.01 |  |
| sorted | 1000000 | parallel-1 | 50.439 | 5.138 | 0.01 | 1.00 |
| sorted | 1000000 | parallel-2 | 27.467 | 5.630 | 0.02 | 1.84 |
| sorted | 1000000 | parallel-4 | 14.634 | 2.766 | 0.04 | 3.45 |
| sorted | 1000000 | parallel-8 | 12.250 | 0.992 | 0.05 | 4.12 |
| sorted | 1000000 | parallel-12 | 11.476 | 0.497 | 0.06 | 4.40 |
| reverse | 1000000 | std | 1.475 | 0.191 | 1.00 |  |
| reverse | 1000000 | sequential | 53.004 | 3.965 | 0.03 |  |
| reverse | 1000000 | parallel-1 | 50.797 | 3.060 | 0.03 | 1.00 |
| reverse | 1000000 | parallel-2 | 28.113 | 2.440 | 0.05 | 1.81 |
| reverse | 1000000 | parallel-4 | 14.860 | 0.738 | 0.10 | 3.42 |
| reverse | 1000000 | parallel-8 | 11.808 | 0.397 | 0.12 | 4.30 |
| reverse | 1000000 | parallel-12 | 11.600 | 3.533 | 0.13 | 4.38 |
