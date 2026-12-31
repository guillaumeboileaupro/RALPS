| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over 1 worker |
|---|---:|---|---:|---:|---:|---:|
| uniform | 1000 | std | 0.010 | 0.006 | 1.00 |  |
| uniform | 1000 | sequential | 0.013 | 0.007 | 0.75 |  |
| uniform | 1000 | parallel-1 | 0.025 | 0.013 | 0.38 | 1.00 |
| uniform | 1000 | parallel-2 | 0.023 | 0.013 | 0.41 | 1.09 |
| uniform | 1000 | parallel-4 | 0.023 | 0.002 | 0.43 | 1.13 |
| uniform | 1000 | parallel-8 | 0.026 | 0.005 | 0.37 | 0.99 |
| uniform | 1000 | parallel-12 | 0.030 | 0.015 | 0.32 | 0.85 |
| log-uniform | 1000 | std | 0.011 | 0.004 | 1.00 |  |
| log-uniform | 1000 | sequential | 0.014 | 0.004 | 0.79 |  |
| log-uniform | 1000 | parallel-1 | 0.024 | 0.011 | 0.44 | 1.00 |
| log-uniform | 1000 | parallel-2 | 0.022 | 0.008 | 0.48 | 1.09 |
| log-uniform | 1000 | parallel-4 | 0.024 | 0.004 | 0.43 | 0.98 |
| log-uniform | 1000 | parallel-8 | 0.029 | 0.010 | 0.37 | 0.83 |
| log-uniform | 1000 | parallel-12 | 0.024 | 0.004 | 0.44 | 1.00 |
| normal | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| normal | 1000 | sequential | 0.012 | 0.000 | 0.75 |  |
| normal | 1000 | parallel-1 | 0.021 | 0.002 | 0.43 | 1.00 |
| normal | 1000 | parallel-2 | 0.021 | 0.001 | 0.44 | 1.01 |
| normal | 1000 | parallel-4 | 0.021 | 0.002 | 0.43 | 1.00 |
| normal | 1000 | parallel-8 | 0.021 | 0.002 | 0.43 | 0.99 |
| normal | 1000 | parallel-12 | 0.021 | 0.000 | 0.44 | 1.01 |
| lognormal | 1000 | std | 0.010 | 0.007 | 1.00 |  |
| lognormal | 1000 | sequential | 0.013 | 0.006 | 0.79 |  |
| lognormal | 1000 | parallel-1 | 0.019 | 0.001 | 0.54 | 1.00 |
| lognormal | 1000 | parallel-2 | 0.019 | 0.001 | 0.52 | 0.97 |
| lognormal | 1000 | parallel-4 | 0.021 | 0.000 | 0.48 | 0.90 |
| lognormal | 1000 | parallel-8 | 0.021 | 0.001 | 0.48 | 0.89 |
| lognormal | 1000 | parallel-12 | 0.023 | 0.003 | 0.44 | 0.82 |
| exponential | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| exponential | 1000 | sequential | 0.012 | 0.000 | 0.75 |  |
| exponential | 1000 | parallel-1 | 0.019 | 0.000 | 0.48 | 1.00 |
| exponential | 1000 | parallel-2 | 0.020 | 0.000 | 0.46 | 0.97 |
| exponential | 1000 | parallel-4 | 0.021 | 0.001 | 0.43 | 0.91 |
| exponential | 1000 | parallel-8 | 0.022 | 0.006 | 0.42 | 0.87 |
| exponential | 1000 | parallel-12 | 0.021 | 0.005 | 0.42 | 0.88 |
| pareto | 1000 | std | 0.005 | 0.000 | 1.00 |  |
| pareto | 1000 | sequential | 0.008 | 0.000 | 0.63 |  |
| pareto | 1000 | parallel-1 | 0.015 | 0.001 | 0.32 | 1.00 |
| pareto | 1000 | parallel-2 | 0.015 | 0.001 | 0.31 | 0.97 |
| pareto | 1000 | parallel-4 | 0.023 | 0.002 | 0.21 | 0.65 |
| pareto | 1000 | parallel-8 | 0.016 | 0.001 | 0.29 | 0.90 |
| pareto | 1000 | parallel-12 | 0.018 | 0.004 | 0.27 | 0.84 |
| zipf | 1000 | std | 0.015 | 0.007 | 1.00 |  |
| zipf | 1000 | sequential | 0.012 | 0.006 | 1.30 |  |
| zipf | 1000 | parallel-1 | 0.018 | 0.000 | 0.82 | 1.00 |
| zipf | 1000 | parallel-2 | 0.019 | 0.001 | 0.77 | 0.94 |
| zipf | 1000 | parallel-4 | 0.021 | 0.001 | 0.71 | 0.87 |
| zipf | 1000 | parallel-8 | 0.021 | 0.000 | 0.71 | 0.87 |
| zipf | 1000 | parallel-12 | 0.020 | 0.000 | 0.75 | 0.92 |
| multimodal | 1000 | std | 0.009 | 0.003 | 1.00 |  |
| multimodal | 1000 | sequential | 0.011 | 0.000 | 0.76 |  |
| multimodal | 1000 | parallel-1 | 0.019 | 0.002 | 0.46 | 1.00 |
| multimodal | 1000 | parallel-2 | 0.020 | 0.001 | 0.44 | 0.96 |
| multimodal | 1000 | parallel-4 | 0.021 | 0.009 | 0.41 | 0.90 |
| multimodal | 1000 | parallel-8 | 0.020 | 0.001 | 0.43 | 0.95 |
| multimodal | 1000 | parallel-12 | 0.021 | 0.001 | 0.41 | 0.89 |
| duplicates | 1000 | std | 0.004 | 0.002 | 1.00 |  |
| duplicates | 1000 | sequential | 0.006 | 0.003 | 0.63 |  |
| duplicates | 1000 | parallel-1 | 0.013 | 0.002 | 0.28 | 1.00 |
| duplicates | 1000 | parallel-2 | 0.014 | 0.003 | 0.27 | 0.96 |
| duplicates | 1000 | parallel-4 | 0.015 | 0.002 | 0.25 | 0.88 |
| duplicates | 1000 | parallel-8 | 0.019 | 0.006 | 0.20 | 0.71 |
| duplicates | 1000 | parallel-12 | 0.014 | 0.000 | 0.26 | 0.93 |
| constant | 1000 | std | 0.001 | 0.000 | 1.00 |  |
| constant | 1000 | sequential | 0.003 | 0.002 | 0.19 |  |
| constant | 1000 | parallel-1 | 0.011 | 0.001 | 0.05 | 1.00 |
| constant | 1000 | parallel-2 | 0.014 | 0.003 | 0.04 | 0.78 |
| constant | 1000 | parallel-4 | 0.013 | 0.003 | 0.04 | 0.80 |
| constant | 1000 | parallel-8 | 0.013 | 0.001 | 0.04 | 0.83 |
| constant | 1000 | parallel-12 | 0.012 | 0.001 | 0.05 | 0.86 |
| clusters | 1000 | std | 0.005 | 0.000 | 1.00 |  |
| clusters | 1000 | sequential | 0.008 | 0.000 | 0.63 |  |
| clusters | 1000 | parallel-1 | 0.015 | 0.001 | 0.34 | 1.00 |
| clusters | 1000 | parallel-2 | 0.017 | 0.002 | 0.30 | 0.88 |
| clusters | 1000 | parallel-4 | 0.017 | 0.001 | 0.29 | 0.84 |
| clusters | 1000 | parallel-8 | 0.024 | 0.001 | 0.21 | 0.61 |
| clusters | 1000 | parallel-12 | 0.017 | 0.000 | 0.29 | 0.84 |
| sorted | 1000 | std | 0.001 | 0.000 | 1.00 |  |
| sorted | 1000 | sequential | 0.003 | 0.002 | 0.16 |  |
| sorted | 1000 | parallel-1 | 0.011 | 0.003 | 0.05 | 1.00 |
| sorted | 1000 | parallel-2 | 0.013 | 0.001 | 0.04 | 0.85 |
| sorted | 1000 | parallel-4 | 0.015 | 0.003 | 0.04 | 0.74 |
| sorted | 1000 | parallel-8 | 0.013 | 0.003 | 0.04 | 0.86 |
| sorted | 1000 | parallel-12 | 0.013 | 0.001 | 0.04 | 0.81 |
| reverse | 1000 | std | 0.001 | 0.000 | 1.00 |  |
| reverse | 1000 | sequential | 0.006 | 0.002 | 0.20 |  |
| reverse | 1000 | parallel-1 | 0.012 | 0.003 | 0.10 | 1.00 |
| reverse | 1000 | parallel-2 | 0.011 | 0.001 | 0.10 | 1.07 |
| reverse | 1000 | parallel-4 | 0.013 | 0.000 | 0.09 | 0.90 |
| reverse | 1000 | parallel-8 | 0.013 | 0.001 | 0.09 | 0.89 |
| reverse | 1000 | parallel-12 | 0.013 | 0.002 | 0.09 | 0.89 |
| uniform | 10000 | std | 0.128 | 0.003 | 1.00 |  |
| uniform | 10000 | sequential | 0.472 | 0.004 | 0.27 |  |
| uniform | 10000 | parallel-1 | 0.496 | 0.008 | 0.26 | 1.00 |
| uniform | 10000 | parallel-2 | 0.440 | 0.006 | 0.29 | 1.13 |
| uniform | 10000 | parallel-4 | 0.414 | 0.007 | 0.31 | 1.20 |
| uniform | 10000 | parallel-8 | 0.407 | 0.011 | 0.31 | 1.22 |
| uniform | 10000 | parallel-12 | 0.407 | 0.007 | 0.32 | 1.22 |
| log-uniform | 10000 | std | 0.124 | 0.004 | 1.00 |  |
| log-uniform | 10000 | sequential | 0.461 | 0.005 | 0.27 |  |
| log-uniform | 10000 | parallel-1 | 0.482 | 0.006 | 0.26 | 1.00 |
| log-uniform | 10000 | parallel-2 | 0.427 | 0.006 | 0.29 | 1.13 |
| log-uniform | 10000 | parallel-4 | 0.443 | 0.006 | 0.28 | 1.09 |
| log-uniform | 10000 | parallel-8 | 0.398 | 0.011 | 0.31 | 1.21 |
| log-uniform | 10000 | parallel-12 | 0.393 | 0.004 | 0.32 | 1.23 |
| normal | 10000 | std | 0.125 | 0.006 | 1.00 |  |
| normal | 10000 | sequential | 0.451 | 0.009 | 0.28 |  |
| normal | 10000 | parallel-1 | 0.476 | 0.022 | 0.26 | 1.00 |
| normal | 10000 | parallel-2 | 0.423 | 0.011 | 0.30 | 1.12 |
| normal | 10000 | parallel-4 | 0.394 | 0.010 | 0.32 | 1.21 |
| normal | 10000 | parallel-8 | 0.390 | 0.006 | 0.32 | 1.22 |
| normal | 10000 | parallel-12 | 0.410 | 0.013 | 0.30 | 1.16 |
| lognormal | 10000 | std | 0.127 | 0.007 | 1.00 |  |
| lognormal | 10000 | sequential | 0.440 | 0.007 | 0.29 |  |
| lognormal | 10000 | parallel-1 | 0.468 | 0.010 | 0.27 | 1.00 |
| lognormal | 10000 | parallel-2 | 0.413 | 0.008 | 0.31 | 1.13 |
| lognormal | 10000 | parallel-4 | 0.390 | 0.025 | 0.32 | 1.20 |
| lognormal | 10000 | parallel-8 | 0.392 | 0.029 | 0.32 | 1.19 |
| lognormal | 10000 | parallel-12 | 0.386 | 0.025 | 0.33 | 1.21 |
| exponential | 10000 | std | 0.125 | 0.001 | 1.00 |  |
| exponential | 10000 | sequential | 0.447 | 0.006 | 0.28 |  |
| exponential | 10000 | parallel-1 | 0.465 | 0.006 | 0.27 | 1.00 |
| exponential | 10000 | parallel-2 | 0.419 | 0.012 | 0.30 | 1.11 |
| exponential | 10000 | parallel-4 | 0.388 | 0.005 | 0.32 | 1.20 |
| exponential | 10000 | parallel-8 | 0.386 | 0.006 | 0.32 | 1.21 |
| exponential | 10000 | parallel-12 | 0.381 | 0.008 | 0.33 | 1.22 |
| pareto | 10000 | std | 0.036 | 0.000 | 1.00 |  |
| pareto | 10000 | sequential | 0.567 | 0.009 | 0.06 |  |
| pareto | 10000 | parallel-1 | 0.585 | 0.003 | 0.06 | 1.00 |
| pareto | 10000 | parallel-2 | 0.582 | 0.003 | 0.06 | 1.01 |
| pareto | 10000 | parallel-4 | 0.578 | 0.006 | 0.06 | 1.01 |
| pareto | 10000 | parallel-8 | 0.625 | 0.003 | 0.06 | 0.94 |
| pareto | 10000 | parallel-12 | 0.646 | 0.044 | 0.06 | 0.91 |
| zipf | 10000 | std | 0.107 | 0.002 | 1.00 |  |
| zipf | 10000 | sequential | 0.889 | 0.012 | 0.12 |  |
| zipf | 10000 | parallel-1 | 0.963 | 0.030 | 0.11 | 1.00 |
| zipf | 10000 | parallel-2 | 0.888 | 0.023 | 0.12 | 1.08 |
| zipf | 10000 | parallel-4 | 0.874 | 0.089 | 0.12 | 1.10 |
| zipf | 10000 | parallel-8 | 0.891 | 0.065 | 0.12 | 1.08 |
| zipf | 10000 | parallel-12 | 0.901 | 0.031 | 0.12 | 1.07 |
| multimodal | 10000 | std | 0.114 | 0.001 | 1.00 |  |
| multimodal | 10000 | sequential | 1.007 | 0.004 | 0.11 |  |
| multimodal | 10000 | parallel-1 | 1.064 | 0.013 | 0.11 | 1.00 |
| multimodal | 10000 | parallel-2 | 1.026 | 0.039 | 0.11 | 1.04 |
| multimodal | 10000 | parallel-4 | 0.985 | 0.021 | 0.12 | 1.08 |
| multimodal | 10000 | parallel-8 | 0.986 | 0.043 | 0.12 | 1.08 |
| multimodal | 10000 | parallel-12 | 1.000 | 0.048 | 0.11 | 1.06 |
| duplicates | 10000 | std | 0.022 | 0.002 | 1.00 |  |
| duplicates | 10000 | sequential | 0.836 | 0.040 | 0.03 |  |
| duplicates | 10000 | parallel-1 | 0.838 | 0.061 | 0.03 | 1.00 |
| duplicates | 10000 | parallel-2 | 0.842 | 0.053 | 0.03 | 0.99 |
| duplicates | 10000 | parallel-4 | 0.834 | 0.036 | 0.03 | 1.00 |
| duplicates | 10000 | parallel-8 | 0.894 | 0.061 | 0.02 | 0.94 |
| duplicates | 10000 | parallel-12 | 0.868 | 0.047 | 0.03 | 0.97 |
| constant | 10000 | std | 0.004 | 0.000 | 1.00 |  |
| constant | 10000 | sequential | 0.025 | 0.001 | 0.16 |  |
| constant | 10000 | parallel-1 | 0.032 | 0.001 | 0.12 | 1.00 |
| constant | 10000 | parallel-2 | 0.033 | 0.001 | 0.12 | 0.98 |
| constant | 10000 | parallel-4 | 0.033 | 0.000 | 0.12 | 0.97 |
| constant | 10000 | parallel-8 | 0.034 | 0.002 | 0.12 | 0.97 |
| constant | 10000 | parallel-12 | 0.036 | 0.001 | 0.11 | 0.91 |
| clusters | 10000 | std | 0.056 | 0.001 | 1.00 |  |
| clusters | 10000 | sequential | 0.913 | 0.005 | 0.06 |  |
| clusters | 10000 | parallel-1 | 0.935 | 0.025 | 0.06 | 1.00 |
| clusters | 10000 | parallel-2 | 0.957 | 0.045 | 0.06 | 0.98 |
| clusters | 10000 | parallel-4 | 0.923 | 0.042 | 0.06 | 1.01 |
| clusters | 10000 | parallel-8 | 0.905 | 0.030 | 0.06 | 1.03 |
| clusters | 10000 | parallel-12 | 0.930 | 0.035 | 0.06 | 1.01 |
| sorted | 10000 | std | 0.004 | 0.001 | 1.00 |  |
| sorted | 10000 | sequential | 0.362 | 0.003 | 0.01 |  |
| sorted | 10000 | parallel-1 | 0.383 | 0.004 | 0.01 | 1.00 |
| sorted | 10000 | parallel-2 | 0.378 | 0.005 | 0.01 | 1.01 |
| sorted | 10000 | parallel-4 | 0.376 | 0.016 | 0.01 | 1.02 |
| sorted | 10000 | parallel-8 | 0.374 | 0.008 | 0.01 | 1.02 |
| sorted | 10000 | parallel-12 | 0.375 | 0.041 | 0.01 | 1.02 |
| reverse | 10000 | std | 0.006 | 0.002 | 1.00 |  |
| reverse | 10000 | sequential | 0.369 | 0.002 | 0.02 |  |
| reverse | 10000 | parallel-1 | 0.395 | 0.022 | 0.02 | 1.00 |
| reverse | 10000 | parallel-2 | 0.377 | 0.010 | 0.02 | 1.05 |
| reverse | 10000 | parallel-4 | 0.372 | 0.018 | 0.02 | 1.06 |
| reverse | 10000 | parallel-8 | 0.391 | 0.010 | 0.02 | 1.01 |
| reverse | 10000 | parallel-12 | 0.391 | 0.043 | 0.02 | 1.01 |
| uniform | 100000 | std | 1.562 | 0.034 | 1.00 |  |
| uniform | 100000 | sequential | 4.087 | 0.129 | 0.38 |  |
| uniform | 100000 | parallel-1 | 4.201 | 0.098 | 0.37 | 1.00 |
| uniform | 100000 | parallel-2 | 2.728 | 0.117 | 0.57 | 1.54 |
| uniform | 100000 | parallel-4 | 2.452 | 0.167 | 0.64 | 1.71 |
| uniform | 100000 | parallel-8 | 2.283 | 0.052 | 0.68 | 1.84 |
| uniform | 100000 | parallel-12 | 2.223 | 0.056 | 0.70 | 1.89 |
| log-uniform | 100000 | std | 1.706 | 0.307 | 1.00 |  |
| log-uniform | 100000 | sequential | 4.739 | 0.720 | 0.36 |  |
| log-uniform | 100000 | parallel-1 | 4.546 | 0.796 | 0.38 | 1.00 |
| log-uniform | 100000 | parallel-2 | 2.925 | 0.502 | 0.58 | 1.55 |
| log-uniform | 100000 | parallel-4 | 2.509 | 0.376 | 0.68 | 1.81 |
| log-uniform | 100000 | parallel-8 | 2.571 | 0.429 | 0.66 | 1.77 |
| log-uniform | 100000 | parallel-12 | 2.413 | 0.365 | 0.71 | 1.88 |
| normal | 100000 | std | 1.573 | 0.008 | 1.00 |  |
| normal | 100000 | sequential | 4.127 | 0.168 | 0.38 |  |
| normal | 100000 | parallel-1 | 4.289 | 0.093 | 0.37 | 1.00 |
| normal | 100000 | parallel-2 | 2.722 | 0.088 | 0.58 | 1.58 |
| normal | 100000 | parallel-4 | 2.417 | 0.188 | 0.65 | 1.77 |
| normal | 100000 | parallel-8 | 2.326 | 0.127 | 0.68 | 1.84 |
| normal | 100000 | parallel-12 | 2.295 | 0.093 | 0.69 | 1.87 |
| lognormal | 100000 | std | 1.539 | 0.342 | 1.00 |  |
| lognormal | 100000 | sequential | 4.367 | 0.863 | 0.35 |  |
| lognormal | 100000 | parallel-1 | 4.278 | 0.826 | 0.36 | 1.00 |
| lognormal | 100000 | parallel-2 | 2.873 | 0.400 | 0.54 | 1.49 |
| lognormal | 100000 | parallel-4 | 2.498 | 0.507 | 0.62 | 1.71 |
| lognormal | 100000 | parallel-8 | 2.314 | 0.384 | 0.66 | 1.85 |
| lognormal | 100000 | parallel-12 | 2.285 | 0.414 | 0.67 | 1.87 |
| exponential | 100000 | std | 1.568 | 0.026 | 1.00 |  |
| exponential | 100000 | sequential | 4.065 | 0.067 | 0.39 |  |
| exponential | 100000 | parallel-1 | 4.192 | 0.053 | 0.37 | 1.00 |
| exponential | 100000 | parallel-2 | 2.684 | 0.062 | 0.58 | 1.56 |
| exponential | 100000 | parallel-4 | 2.646 | 0.099 | 0.59 | 1.58 |
| exponential | 100000 | parallel-8 | 2.250 | 0.079 | 0.70 | 1.86 |
| exponential | 100000 | parallel-12 | 2.200 | 0.025 | 0.71 | 1.91 |
| pareto | 100000 | std | 0.372 | 0.005 | 1.00 |  |
| pareto | 100000 | sequential | 4.492 | 0.064 | 0.08 |  |
| pareto | 100000 | parallel-1 | 4.629 | 0.042 | 0.08 | 1.00 |
| pareto | 100000 | parallel-2 | 3.209 | 0.025 | 0.12 | 1.44 |
| pareto | 100000 | parallel-4 | 3.150 | 0.052 | 0.12 | 1.47 |
| pareto | 100000 | parallel-8 | 3.231 | 0.082 | 0.12 | 1.43 |
| pareto | 100000 | parallel-12 | 3.241 | 0.068 | 0.11 | 1.43 |
| zipf | 100000 | std | 1.148 | 0.202 | 1.00 |  |
| zipf | 100000 | sequential | 7.032 | 1.264 | 0.16 |  |
| zipf | 100000 | parallel-1 | 6.800 | 1.392 | 0.17 | 1.00 |
| zipf | 100000 | parallel-2 | 4.657 | 0.775 | 0.25 | 1.46 |
| zipf | 100000 | parallel-4 | 4.468 | 0.899 | 0.26 | 1.52 |
| zipf | 100000 | parallel-8 | 4.457 | 0.786 | 0.26 | 1.53 |
| zipf | 100000 | parallel-12 | 4.414 | 0.796 | 0.26 | 1.54 |
| multimodal | 100000 | std | 0.890 | 0.031 | 1.00 |  |
| multimodal | 100000 | sequential | 6.736 | 0.460 | 0.13 |  |
| multimodal | 100000 | parallel-1 | 6.797 | 0.367 | 0.13 | 1.00 |
| multimodal | 100000 | parallel-2 | 4.548 | 0.082 | 0.20 | 1.49 |
| multimodal | 100000 | parallel-4 | 4.459 | 0.283 | 0.20 | 1.52 |
| multimodal | 100000 | parallel-8 | 4.454 | 0.053 | 0.20 | 1.53 |
| multimodal | 100000 | parallel-12 | 4.332 | 0.038 | 0.21 | 1.57 |
| duplicates | 100000 | std | 0.205 | 0.046 | 1.00 |  |
| duplicates | 100000 | sequential | 5.082 | 1.250 | 0.04 |  |
| duplicates | 100000 | parallel-1 | 4.979 | 1.091 | 0.04 | 1.00 |
| duplicates | 100000 | parallel-2 | 3.547 | 0.824 | 0.06 | 1.40 |
| duplicates | 100000 | parallel-4 | 3.771 | 0.775 | 0.05 | 1.32 |
| duplicates | 100000 | parallel-8 | 3.768 | 0.634 | 0.05 | 1.32 |
| duplicates | 100000 | parallel-12 | 3.866 | 0.623 | 0.05 | 1.29 |
| constant | 100000 | std | 0.059 | 0.001 | 1.00 |  |
| constant | 100000 | sequential | 0.270 | 0.017 | 0.22 |  |
| constant | 100000 | parallel-1 | 0.294 | 0.013 | 0.20 | 1.00 |
| constant | 100000 | parallel-2 | 0.189 | 0.012 | 0.31 | 1.55 |
| constant | 100000 | parallel-4 | 0.182 | 0.008 | 0.33 | 1.62 |
| constant | 100000 | parallel-8 | 0.240 | 0.020 | 0.25 | 1.23 |
| constant | 100000 | parallel-12 | 0.216 | 0.044 | 0.27 | 1.36 |
| clusters | 100000 | std | 0.689 | 0.041 | 1.00 |  |
| clusters | 100000 | sequential | 7.526 | 0.339 | 0.09 |  |
| clusters | 100000 | parallel-1 | 7.696 | 0.550 | 0.09 | 1.00 |
| clusters | 100000 | parallel-2 | 5.038 | 0.136 | 0.14 | 1.53 |
| clusters | 100000 | parallel-4 | 4.893 | 0.316 | 0.14 | 1.57 |
| clusters | 100000 | parallel-8 | 4.864 | 0.381 | 0.14 | 1.58 |
| clusters | 100000 | parallel-12 | 4.850 | 0.231 | 0.14 | 1.59 |
| sorted | 100000 | std | 0.061 | 0.002 | 1.00 |  |
| sorted | 100000 | sequential | 2.943 | 0.055 | 0.02 |  |
| sorted | 100000 | parallel-1 | 3.105 | 0.121 | 0.02 | 1.00 |
| sorted | 100000 | parallel-2 | 2.111 | 0.064 | 0.03 | 1.47 |
| sorted | 100000 | parallel-4 | 2.024 | 0.067 | 0.03 | 1.53 |
| sorted | 100000 | parallel-8 | 2.018 | 0.035 | 0.03 | 1.54 |
| sorted | 100000 | parallel-12 | 2.007 | 0.059 | 0.03 | 1.55 |
| reverse | 100000 | std | 0.092 | 0.015 | 1.00 |  |
| reverse | 100000 | sequential | 3.052 | 0.129 | 0.03 |  |
| reverse | 100000 | parallel-1 | 3.226 | 0.157 | 0.03 | 1.00 |
| reverse | 100000 | parallel-2 | 2.269 | 0.295 | 0.04 | 1.42 |
| reverse | 100000 | parallel-4 | 2.042 | 0.083 | 0.05 | 1.58 |
| reverse | 100000 | parallel-8 | 2.138 | 0.440 | 0.04 | 1.51 |
| reverse | 100000 | parallel-12 | 2.056 | 0.097 | 0.04 | 1.57 |
| uniform | 1000000 | std | 18.628 | 0.622 | 1.00 |  |
| uniform | 1000000 | sequential | 60.584 | 1.504 | 0.31 |  |
| uniform | 1000000 | parallel-1 | 61.353 | 2.723 | 0.30 | 1.00 |
| uniform | 1000000 | parallel-2 | 32.241 | 0.792 | 0.58 | 1.90 |
| uniform | 1000000 | parallel-4 | 17.432 | 0.875 | 1.07 | 3.52 |
| uniform | 1000000 | parallel-8 | 13.667 | 1.345 | 1.36 | 4.49 |
| uniform | 1000000 | parallel-12 | 12.637 | 0.229 | 1.47 | 4.86 |
| log-uniform | 1000000 | std | 19.608 | 1.979 | 1.00 |  |
| log-uniform | 1000000 | sequential | 59.533 | 3.898 | 0.33 |  |
| log-uniform | 1000000 | parallel-1 | 59.746 | 4.838 | 0.33 | 1.00 |
| log-uniform | 1000000 | parallel-2 | 31.403 | 3.638 | 0.62 | 1.90 |
| log-uniform | 1000000 | parallel-4 | 17.773 | 1.674 | 1.10 | 3.36 |
| log-uniform | 1000000 | parallel-8 | 13.690 | 1.355 | 1.43 | 4.36 |
| log-uniform | 1000000 | parallel-12 | 12.809 | 0.609 | 1.53 | 4.66 |
| normal | 1000000 | std | 18.484 | 0.375 | 1.00 |  |
| normal | 1000000 | sequential | 59.435 | 0.887 | 0.31 |  |
| normal | 1000000 | parallel-1 | 61.348 | 1.802 | 0.30 | 1.00 |
| normal | 1000000 | parallel-2 | 31.956 | 1.287 | 0.58 | 1.92 |
| normal | 1000000 | parallel-4 | 17.320 | 0.768 | 1.07 | 3.54 |
| normal | 1000000 | parallel-8 | 13.913 | 0.402 | 1.33 | 4.41 |
| normal | 1000000 | parallel-12 | 12.749 | 0.712 | 1.45 | 4.81 |
| lognormal | 1000000 | std | 16.933 | 1.185 | 1.00 |  |
| lognormal | 1000000 | sequential | 58.543 | 3.185 | 0.29 |  |
| lognormal | 1000000 | parallel-1 | 59.104 | 3.222 | 0.29 | 1.00 |
| lognormal | 1000000 | parallel-2 | 31.900 | 2.076 | 0.53 | 1.85 |
| lognormal | 1000000 | parallel-4 | 17.375 | 0.352 | 0.97 | 3.40 |
| lognormal | 1000000 | parallel-8 | 14.600 | 1.205 | 1.16 | 4.05 |
| lognormal | 1000000 | parallel-12 | 12.600 | 0.652 | 1.34 | 4.69 |
| exponential | 1000000 | std | 18.723 | 0.412 | 1.00 |  |
| exponential | 1000000 | sequential | 59.298 | 1.168 | 0.32 |  |
| exponential | 1000000 | parallel-1 | 61.009 | 3.026 | 0.31 | 1.00 |
| exponential | 1000000 | parallel-2 | 31.865 | 4.626 | 0.59 | 1.91 |
| exponential | 1000000 | parallel-4 | 17.259 | 0.395 | 1.08 | 3.53 |
| exponential | 1000000 | parallel-8 | 13.494 | 0.377 | 1.39 | 4.52 |
| exponential | 1000000 | parallel-12 | 12.389 | 0.686 | 1.51 | 4.92 |
| pareto | 1000000 | std | 4.430 | 0.194 | 1.00 |  |
| pareto | 1000000 | sequential | 48.603 | 2.865 | 0.09 |  |
| pareto | 1000000 | parallel-1 | 49.256 | 1.358 | 0.09 | 1.00 |
| pareto | 1000000 | parallel-2 | 26.157 | 0.509 | 0.17 | 1.88 |
| pareto | 1000000 | parallel-4 | 14.770 | 0.530 | 0.30 | 3.33 |
| pareto | 1000000 | parallel-8 | 13.803 | 0.718 | 0.32 | 3.57 |
| pareto | 1000000 | parallel-12 | 12.270 | 0.777 | 0.36 | 4.01 |
| zipf | 1000000 | std | 12.634 | 0.838 | 1.00 |  |
| zipf | 1000000 | sequential | 82.348 | 1.195 | 0.15 |  |
| zipf | 1000000 | parallel-1 | 81.412 | 4.552 | 0.16 | 1.00 |
| zipf | 1000000 | parallel-2 | 44.507 | 1.185 | 0.28 | 1.83 |
| zipf | 1000000 | parallel-4 | 24.700 | 1.126 | 0.51 | 3.30 |
| zipf | 1000000 | parallel-8 | 18.624 | 0.574 | 0.68 | 4.37 |
| zipf | 1000000 | parallel-12 | 17.017 | 0.955 | 0.74 | 4.78 |
| multimodal | 1000000 | std | 12.339 | 1.525 | 1.00 |  |
| multimodal | 1000000 | sequential | 95.062 | 6.904 | 0.13 |  |
| multimodal | 1000000 | parallel-1 | 94.165 | 5.418 | 0.13 | 1.00 |
| multimodal | 1000000 | parallel-2 | 49.969 | 1.470 | 0.25 | 1.88 |
| multimodal | 1000000 | parallel-4 | 27.577 | 1.766 | 0.45 | 3.41 |
| multimodal | 1000000 | parallel-8 | 20.342 | 0.878 | 0.61 | 4.63 |
| multimodal | 1000000 | parallel-12 | 19.086 | 1.653 | 0.65 | 4.93 |
| duplicates | 1000000 | std | 2.875 | 0.114 | 1.00 |  |
| duplicates | 1000000 | sequential | 62.042 | 1.829 | 0.05 |  |
| duplicates | 1000000 | parallel-1 | 63.044 | 0.717 | 0.05 | 1.00 |
| duplicates | 1000000 | parallel-2 | 34.320 | 1.653 | 0.08 | 1.84 |
| duplicates | 1000000 | parallel-4 | 19.734 | 0.689 | 0.15 | 3.19 |
| duplicates | 1000000 | parallel-8 | 15.453 | 0.798 | 0.19 | 4.08 |
| duplicates | 1000000 | parallel-12 | 14.040 | 0.382 | 0.20 | 4.49 |
| constant | 1000000 | std | 0.669 | 0.018 | 1.00 |  |
| constant | 1000000 | sequential | 3.125 | 0.013 | 0.21 |  |
| constant | 1000000 | parallel-1 | 3.207 | 0.039 | 0.21 | 1.00 |
| constant | 1000000 | parallel-2 | 1.741 | 0.043 | 0.38 | 1.84 |
| constant | 1000000 | parallel-4 | 1.026 | 0.020 | 0.65 | 3.12 |
| constant | 1000000 | parallel-8 | 0.906 | 0.087 | 0.74 | 3.54 |
| constant | 1000000 | parallel-12 | 0.919 | 0.048 | 0.73 | 3.49 |
| clusters | 1000000 | std | 8.521 | 1.140 | 1.00 |  |
| clusters | 1000000 | sequential | 82.930 | 5.143 | 0.10 |  |
| clusters | 1000000 | parallel-1 | 82.123 | 4.298 | 0.10 | 1.00 |
| clusters | 1000000 | parallel-2 | 43.634 | 2.862 | 0.20 | 1.88 |
| clusters | 1000000 | parallel-4 | 23.643 | 1.293 | 0.36 | 3.47 |
| clusters | 1000000 | parallel-8 | 18.810 | 1.918 | 0.45 | 4.37 |
| clusters | 1000000 | parallel-12 | 17.440 | 2.033 | 0.49 | 4.71 |
| sorted | 1000000 | std | 0.629 | 0.028 | 1.00 |  |
| sorted | 1000000 | sequential | 46.933 | 1.300 | 0.01 |  |
| sorted | 1000000 | parallel-1 | 48.243 | 2.629 | 0.01 | 1.00 |
| sorted | 1000000 | parallel-2 | 25.311 | 0.796 | 0.02 | 1.91 |
| sorted | 1000000 | parallel-4 | 13.778 | 0.565 | 0.05 | 3.50 |
| sorted | 1000000 | parallel-8 | 11.442 | 0.590 | 0.05 | 4.22 |
| sorted | 1000000 | parallel-12 | 10.958 | 0.380 | 0.06 | 4.40 |
| reverse | 1000000 | std | 1.527 | 0.178 | 1.00 |  |
| reverse | 1000000 | sequential | 49.855 | 3.597 | 0.03 |  |
| reverse | 1000000 | parallel-1 | 50.748 | 2.472 | 0.03 | 1.00 |
| reverse | 1000000 | parallel-2 | 26.882 | 2.865 | 0.06 | 1.89 |
| reverse | 1000000 | parallel-4 | 15.649 | 0.773 | 0.10 | 3.24 |
| reverse | 1000000 | parallel-8 | 12.344 | 0.735 | 0.12 | 4.11 |
| reverse | 1000000 | parallel-12 | 11.388 | 0.575 | 0.13 | 4.46 |
| uniform | 10000000 | std | 237.936 | 20.944 | 1.00 |  |
| uniform | 10000000 | sequential | 570.027 | 68.963 | 0.42 |  |
| uniform | 10000000 | parallel-1 | 588.916 | 32.863 | 0.40 | 1.00 |
| uniform | 10000000 | parallel-2 | 327.477 | 6.391 | 0.73 | 1.80 |
| uniform | 10000000 | parallel-4 | 196.049 | 15.280 | 1.21 | 3.00 |
| uniform | 10000000 | parallel-8 | 148.702 | 9.739 | 1.60 | 3.96 |
| uniform | 10000000 | parallel-12 | 137.908 | 2.889 | 1.73 | 4.27 |
| log-uniform | 10000000 | std | 241.894 | 18.395 | 1.00 |  |
| log-uniform | 10000000 | sequential | 569.483 | 64.650 | 0.42 |  |
| log-uniform | 10000000 | parallel-1 | 579.821 | 23.381 | 0.42 | 1.00 |
| log-uniform | 10000000 | parallel-2 | 321.669 | 3.286 | 0.75 | 1.80 |
| log-uniform | 10000000 | parallel-4 | 192.104 | 12.001 | 1.26 | 3.02 |
| log-uniform | 10000000 | parallel-8 | 151.434 | 14.159 | 1.60 | 3.83 |
| log-uniform | 10000000 | parallel-12 | 143.278 | 4.751 | 1.69 | 4.05 |
| normal | 10000000 | std | 242.127 | 13.098 | 1.00 |  |
| normal | 10000000 | sequential | 576.253 | 40.093 | 0.42 |  |
| normal | 10000000 | parallel-1 | 562.689 | 33.237 | 0.43 | 1.00 |
| normal | 10000000 | parallel-2 | 326.263 | 6.343 | 0.74 | 1.72 |
| normal | 10000000 | parallel-4 | 193.459 | 10.286 | 1.25 | 2.91 |
| normal | 10000000 | parallel-8 | 149.401 | 9.725 | 1.62 | 3.77 |
| normal | 10000000 | parallel-12 | 138.304 | 12.889 | 1.75 | 4.07 |
| lognormal | 10000000 | std | 189.121 | 21.024 | 1.00 |  |
| lognormal | 10000000 | sequential | 564.322 | 23.386 | 0.34 |  |
| lognormal | 10000000 | parallel-1 | 565.528 | 15.370 | 0.33 | 1.00 |
| lognormal | 10000000 | parallel-2 | 315.663 | 10.469 | 0.60 | 1.79 |
| lognormal | 10000000 | parallel-4 | 188.629 | 6.090 | 1.00 | 3.00 |
| lognormal | 10000000 | parallel-8 | 143.366 | 8.978 | 1.32 | 3.94 |
| lognormal | 10000000 | parallel-12 | 128.149 | 3.126 | 1.48 | 4.41 |
| exponential | 10000000 | std | 236.843 | 11.229 | 1.00 |  |
| exponential | 10000000 | sequential | 784.936 | 27.406 | 0.30 |  |
| exponential | 10000000 | parallel-1 | 785.344 | 27.431 | 0.30 | 1.00 |
| exponential | 10000000 | parallel-2 | 437.712 | 13.635 | 0.54 | 1.79 |
| exponential | 10000000 | parallel-4 | 242.177 | 3.896 | 0.98 | 3.24 |
| exponential | 10000000 | parallel-8 | 178.950 | 10.669 | 1.32 | 4.39 |
| exponential | 10000000 | parallel-12 | 177.063 | 13.081 | 1.34 | 4.44 |
| pareto | 10000000 | std | 61.836 | 6.845 | 1.00 |  |
| pareto | 10000000 | sequential | 490.688 | 20.757 | 0.13 |  |
| pareto | 10000000 | parallel-1 | 490.029 | 16.323 | 0.13 | 1.00 |
| pareto | 10000000 | parallel-2 | 279.594 | 5.489 | 0.22 | 1.75 |
| pareto | 10000000 | parallel-4 | 167.657 | 8.877 | 0.37 | 2.92 |
| pareto | 10000000 | parallel-8 | 130.125 | 5.205 | 0.48 | 3.77 |
| pareto | 10000000 | parallel-12 | 121.991 | 10.814 | 0.51 | 4.02 |
| zipf | 10000000 | std | 155.003 | 6.795 | 1.00 |  |
| zipf | 10000000 | sequential | 807.232 | 18.510 | 0.19 |  |
| zipf | 10000000 | parallel-1 | 821.138 | 12.504 | 0.19 | 1.00 |
| zipf | 10000000 | parallel-2 | 437.547 | 12.572 | 0.35 | 1.88 |
| zipf | 10000000 | parallel-4 | 248.970 | 3.921 | 0.62 | 3.30 |
| zipf | 10000000 | parallel-8 | 180.721 | 9.424 | 0.86 | 4.54 |
| zipf | 10000000 | parallel-12 | 165.624 | 11.481 | 0.94 | 4.96 |
| multimodal | 10000000 | std | 152.898 | 6.409 | 1.00 |  |
| multimodal | 10000000 | sequential | 902.592 | 47.338 | 0.17 |  |
| multimodal | 10000000 | parallel-1 | 930.033 | 48.110 | 0.16 | 1.00 |
| multimodal | 10000000 | parallel-2 | 499.250 | 6.066 | 0.31 | 1.86 |
| multimodal | 10000000 | parallel-4 | 283.694 | 10.729 | 0.54 | 3.28 |
| multimodal | 10000000 | parallel-8 | 194.671 | 4.746 | 0.79 | 4.78 |
| multimodal | 10000000 | parallel-12 | 169.765 | 17.754 | 0.90 | 5.48 |
| duplicates | 10000000 | std | 43.679 | 4.958 | 1.00 |  |
| duplicates | 10000000 | sequential | 634.743 | 13.186 | 0.07 |  |
| duplicates | 10000000 | parallel-1 | 618.236 | 23.304 | 0.07 | 1.00 |
| duplicates | 10000000 | parallel-2 | 370.689 | 6.712 | 0.12 | 1.67 |
| duplicates | 10000000 | parallel-4 | 219.487 | 4.319 | 0.20 | 2.82 |
| duplicates | 10000000 | parallel-8 | 156.659 | 8.496 | 0.28 | 3.95 |
| duplicates | 10000000 | parallel-12 | 137.284 | 9.303 | 0.32 | 4.50 |
| constant | 10000000 | std | 7.136 | 0.796 | 1.00 |  |
| constant | 10000000 | sequential | 30.772 | 0.402 | 0.23 |  |
| constant | 10000000 | parallel-1 | 30.994 | 5.231 | 0.23 | 1.00 |
| constant | 10000000 | parallel-2 | 16.132 | 0.548 | 0.44 | 1.92 |
| constant | 10000000 | parallel-4 | 8.437 | 0.377 | 0.85 | 3.67 |
| constant | 10000000 | parallel-8 | 6.420 | 0.313 | 1.11 | 4.83 |
| constant | 10000000 | parallel-12 | 5.549 | 0.565 | 1.29 | 5.59 |
| clusters | 10000000 | std | 110.025 | 10.710 | 1.00 |  |
| clusters | 10000000 | sequential | 811.535 | 24.883 | 0.14 |  |
| clusters | 10000000 | parallel-1 | 791.816 | 15.835 | 0.14 | 1.00 |
| clusters | 10000000 | parallel-2 | 436.575 | 20.340 | 0.25 | 1.81 |
| clusters | 10000000 | parallel-4 | 247.462 | 7.155 | 0.44 | 3.20 |
| clusters | 10000000 | parallel-8 | 175.502 | 7.357 | 0.63 | 4.51 |
| clusters | 10000000 | parallel-12 | 155.029 | 8.449 | 0.71 | 5.11 |
| sorted | 10000000 | std | 6.673 | 0.256 | 1.00 |  |
| sorted | 10000000 | sequential | 436.420 | 25.352 | 0.02 |  |
| sorted | 10000000 | parallel-1 | 445.315 | 7.956 | 0.01 | 1.00 |
| sorted | 10000000 | parallel-2 | 247.173 | 12.044 | 0.03 | 1.80 |
| sorted | 10000000 | parallel-4 | 149.918 | 7.092 | 0.04 | 2.97 |
| sorted | 10000000 | parallel-8 | 115.045 | 7.343 | 0.06 | 3.87 |
| sorted | 10000000 | parallel-12 | 109.128 | 7.114 | 0.06 | 4.08 |
| reverse | 10000000 | std | 17.310 | 0.680 | 1.00 |  |
| reverse | 10000000 | sequential | 447.495 | 18.434 | 0.04 |  |
| reverse | 10000000 | parallel-1 | 443.234 | 22.334 | 0.04 | 1.00 |
| reverse | 10000000 | parallel-2 | 254.469 | 11.104 | 0.07 | 1.74 |
| reverse | 10000000 | parallel-4 | 155.586 | 8.948 | 0.11 | 2.85 |
| reverse | 10000000 | parallel-8 | 119.968 | 4.302 | 0.14 | 3.69 |
| reverse | 10000000 | parallel-12 | 117.391 | 4.585 | 0.15 | 3.78 |
