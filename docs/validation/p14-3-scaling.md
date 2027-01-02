| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over 1 worker | Speedup over Rayon |
|---|---:|---|---:|---:|---:|---:|---:|
| uniform | 1000 | std | 0.009 | 0.001 | 1.00 |  |  |
| uniform | 1000 | sequential | 0.009 | 0.000 | 1.02 |  |  |
| uniform | 1000 | parallel-1 | 0.008 | 0.000 | 1.05 | 1.00 | 3.19 |
| uniform | 1000 | parallel-2 | 0.008 | 0.000 | 1.05 | 1.00 | 2.73 |
| uniform | 1000 | parallel-4 | 0.009 | 0.000 | 1.02 | 0.98 | 2.62 |
| uniform | 1000 | parallel-8 | 0.009 | 0.000 | 1.01 | 0.97 | 2.49 |
| uniform | 1000 | parallel-12 | 0.008 | 0.000 | 1.05 | 1.00 | 2.54 |
| uniform | 1000 | rayon-1 | 0.027 | 0.004 | 0.33 | 1.00 |  |
| uniform | 1000 | rayon-2 | 0.023 | 0.003 | 0.38 | 1.17 |  |
| uniform | 1000 | rayon-4 | 0.023 | 0.002 | 0.39 | 1.19 |  |
| uniform | 1000 | rayon-8 | 0.022 | 0.001 | 0.41 | 1.24 |  |
| uniform | 1000 | rayon-12 | 0.022 | 0.002 | 0.41 | 1.25 |  |
| uniform | 1000 | samplesort-1 | 0.009 | 0.001 | 1.03 | 1.00 | 3.12 |
| uniform | 1000 | samplesort-2 | 0.008 | 0.000 | 1.05 | 1.02 | 2.73 |
| uniform | 1000 | samplesort-4 | 0.008 | 0.000 | 1.05 | 1.02 | 2.67 |
| uniform | 1000 | samplesort-8 | 0.009 | 0.000 | 1.00 | 0.97 | 2.45 |
| uniform | 1000 | samplesort-12 | 0.009 | 0.000 | 1.03 | 1.00 | 2.50 |
| log-uniform | 1000 | std | 0.014 | 0.003 | 1.00 |  |  |
| log-uniform | 1000 | sequential | 0.014 | 0.001 | 1.00 |  |  |
| log-uniform | 1000 | parallel-1 | 0.013 | 0.006 | 1.04 | 1.00 | 1.60 |
| log-uniform | 1000 | parallel-2 | 0.014 | 0.004 | 1.03 | 0.99 | 1.70 |
| log-uniform | 1000 | parallel-4 | 0.013 | 0.004 | 1.03 | 0.99 | 1.55 |
| log-uniform | 1000 | parallel-8 | 0.014 | 0.006 | 1.02 | 0.98 | 2.57 |
| log-uniform | 1000 | parallel-12 | 0.014 | 0.004 | 1.02 | 0.98 | 1.71 |
| log-uniform | 1000 | rayon-1 | 0.021 | 0.003 | 0.65 | 1.00 |  |
| log-uniform | 1000 | rayon-2 | 0.023 | 0.006 | 0.60 | 0.93 |  |
| log-uniform | 1000 | rayon-4 | 0.021 | 0.001 | 0.67 | 1.03 |  |
| log-uniform | 1000 | rayon-8 | 0.035 | 0.003 | 0.40 | 0.61 |  |
| log-uniform | 1000 | rayon-12 | 0.023 | 0.004 | 0.60 | 0.92 |  |
| log-uniform | 1000 | samplesort-1 | 0.011 | 0.004 | 1.24 | 1.00 | 1.90 |
| log-uniform | 1000 | samplesort-2 | 0.014 | 0.001 | 1.00 | 0.81 | 1.67 |
| log-uniform | 1000 | samplesort-4 | 0.013 | 0.001 | 1.03 | 0.83 | 1.55 |
| log-uniform | 1000 | samplesort-8 | 0.013 | 0.005 | 1.08 | 0.87 | 2.71 |
| log-uniform | 1000 | samplesort-12 | 0.014 | 0.000 | 1.00 | 0.81 | 1.68 |
| normal | 1000 | std | 0.008 | 0.000 | 1.00 |  |  |
| normal | 1000 | sequential | 0.008 | 0.000 | 0.98 |  |  |
| normal | 1000 | parallel-1 | 0.008 | 0.000 | 1.02 | 1.00 | 2.51 |
| normal | 1000 | parallel-2 | 0.008 | 0.000 | 1.03 | 1.00 | 2.75 |
| normal | 1000 | parallel-4 | 0.008 | 0.000 | 1.01 | 0.98 | 2.90 |
| normal | 1000 | parallel-8 | 0.008 | 0.001 | 1.00 | 0.97 | 2.95 |
| normal | 1000 | parallel-12 | 0.008 | 0.000 | 1.03 | 1.01 | 2.96 |
| normal | 1000 | rayon-1 | 0.019 | 0.003 | 0.41 | 1.00 |  |
| normal | 1000 | rayon-2 | 0.021 | 0.001 | 0.37 | 0.92 |  |
| normal | 1000 | rayon-4 | 0.023 | 0.001 | 0.35 | 0.85 |  |
| normal | 1000 | rayon-8 | 0.023 | 0.004 | 0.34 | 0.83 |  |
| normal | 1000 | rayon-12 | 0.023 | 0.001 | 0.35 | 0.85 |  |
| normal | 1000 | samplesort-1 | 0.008 | 0.006 | 0.99 | 1.00 | 2.42 |
| normal | 1000 | samplesort-2 | 0.008 | 0.000 | 1.01 | 1.03 | 2.72 |
| normal | 1000 | samplesort-4 | 0.008 | 0.000 | 1.01 | 1.03 | 2.93 |
| normal | 1000 | samplesort-8 | 0.008 | 0.001 | 0.98 | 1.00 | 2.91 |
| normal | 1000 | samplesort-12 | 0.008 | 0.000 | 1.01 | 1.02 | 2.89 |
| lognormal | 1000 | std | 0.008 | 0.000 | 1.00 |  |  |
| lognormal | 1000 | sequential | 0.008 | 0.000 | 1.00 |  |  |
| lognormal | 1000 | parallel-1 | 0.008 | 0.000 | 1.01 | 1.00 | 2.49 |
| lognormal | 1000 | parallel-2 | 0.008 | 0.000 | 1.00 | 0.99 | 3.72 |
| lognormal | 1000 | parallel-4 | 0.008 | 0.000 | 1.00 | 0.99 | 2.65 |
| lognormal | 1000 | parallel-8 | 0.008 | 0.000 | 1.00 | 0.99 | 2.69 |
| lognormal | 1000 | parallel-12 | 0.008 | 0.000 | 1.01 | 1.00 | 2.59 |
| lognormal | 1000 | rayon-1 | 0.019 | 0.002 | 0.41 | 1.00 |  |
| lognormal | 1000 | rayon-2 | 0.029 | 0.003 | 0.27 | 0.66 |  |
| lognormal | 1000 | rayon-4 | 0.020 | 0.001 | 0.38 | 0.93 |  |
| lognormal | 1000 | rayon-8 | 0.021 | 0.004 | 0.37 | 0.92 |  |
| lognormal | 1000 | rayon-12 | 0.020 | 0.001 | 0.39 | 0.96 |  |
| lognormal | 1000 | samplesort-1 | 0.008 | 0.000 | 1.00 | 1.00 | 2.47 |
| lognormal | 1000 | samplesort-2 | 0.008 | 0.000 | 1.01 | 1.01 | 3.74 |
| lognormal | 1000 | samplesort-4 | 0.008 | 0.000 | 1.00 | 1.00 | 2.65 |
| lognormal | 1000 | samplesort-8 | 0.008 | 0.000 | 0.99 | 0.99 | 2.67 |
| lognormal | 1000 | samplesort-12 | 0.008 | 0.000 | 1.00 | 1.00 | 2.59 |
| exponential | 1000 | std | 0.008 | 0.000 | 1.00 |  |  |
| exponential | 1000 | sequential | 0.008 | 0.000 | 1.01 |  |  |
| exponential | 1000 | parallel-1 | 0.008 | 0.000 | 1.02 | 1.00 | 2.34 |
| exponential | 1000 | parallel-2 | 0.008 | 0.000 | 1.01 | 0.99 | 3.24 |
| exponential | 1000 | parallel-4 | 0.008 | 0.000 | 1.01 | 0.99 | 2.38 |
| exponential | 1000 | parallel-8 | 0.008 | 0.000 | 1.00 | 0.98 | 2.74 |
| exponential | 1000 | parallel-12 | 0.008 | 0.000 | 1.02 | 1.00 | 2.53 |
| exponential | 1000 | rayon-1 | 0.018 | 0.004 | 0.44 | 1.00 |  |
| exponential | 1000 | rayon-2 | 0.026 | 0.010 | 0.31 | 0.72 |  |
| exponential | 1000 | rayon-4 | 0.019 | 0.000 | 0.42 | 0.97 |  |
| exponential | 1000 | rayon-8 | 0.022 | 0.002 | 0.37 | 0.84 |  |
| exponential | 1000 | rayon-12 | 0.020 | 0.005 | 0.40 | 0.92 |  |
| exponential | 1000 | samplesort-1 | 0.008 | 0.001 | 1.01 | 1.00 | 2.32 |
| exponential | 1000 | samplesort-2 | 0.008 | 0.000 | 1.02 | 1.01 | 3.26 |
| exponential | 1000 | samplesort-4 | 0.008 | 0.000 | 1.02 | 1.01 | 2.41 |
| exponential | 1000 | samplesort-8 | 0.008 | 0.000 | 1.01 | 0.99 | 2.75 |
| exponential | 1000 | samplesort-12 | 0.008 | 0.000 | 1.02 | 1.01 | 2.55 |
| pareto | 1000 | std | 0.004 | 0.001 | 1.00 |  |  |
| pareto | 1000 | sequential | 0.004 | 0.000 | 0.98 |  |  |
| pareto | 1000 | parallel-1 | 0.004 | 0.000 | 1.01 | 1.00 | 2.64 |
| pareto | 1000 | parallel-2 | 0.004 | 0.001 | 1.00 | 0.99 | 2.86 |
| pareto | 1000 | parallel-4 | 0.004 | 0.001 | 0.98 | 0.98 | 2.82 |
| pareto | 1000 | parallel-8 | 0.004 | 0.000 | 0.99 | 0.98 | 3.02 |
| pareto | 1000 | parallel-12 | 0.004 | 0.000 | 1.01 | 1.00 | 2.91 |
| pareto | 1000 | rayon-1 | 0.011 | 0.001 | 0.38 | 1.00 |  |
| pareto | 1000 | rayon-2 | 0.012 | 0.001 | 0.35 | 0.92 |  |
| pareto | 1000 | rayon-4 | 0.012 | 0.000 | 0.35 | 0.92 |  |
| pareto | 1000 | rayon-8 | 0.012 | 0.001 | 0.33 | 0.86 |  |
| pareto | 1000 | rayon-12 | 0.012 | 0.001 | 0.35 | 0.91 |  |
| pareto | 1000 | samplesort-1 | 0.004 | 0.001 | 0.99 | 1.00 | 2.60 |
| pareto | 1000 | samplesort-2 | 0.004 | 0.001 | 1.01 | 1.01 | 2.88 |
| pareto | 1000 | samplesort-4 | 0.004 | 0.000 | 1.01 | 1.02 | 2.89 |
| pareto | 1000 | samplesort-8 | 0.004 | 0.000 | 0.98 | 0.98 | 2.99 |
| pareto | 1000 | samplesort-12 | 0.005 | 0.003 | 0.83 | 0.83 | 2.38 |
| zipf | 1000 | std | 0.007 | 0.000 | 1.00 |  |  |
| zipf | 1000 | sequential | 0.007 | 0.000 | 0.99 |  |  |
| zipf | 1000 | parallel-1 | 0.007 | 0.000 | 1.01 | 1.00 | 2.09 |
| zipf | 1000 | parallel-2 | 0.007 | 0.000 | 1.01 | 1.00 | 2.39 |
| zipf | 1000 | parallel-4 | 0.007 | 0.000 | 1.00 | 0.99 | 2.44 |
| zipf | 1000 | parallel-8 | 0.007 | 0.001 | 0.99 | 0.98 | 2.86 |
| zipf | 1000 | parallel-12 | 0.007 | 0.000 | 1.01 | 1.00 | 2.48 |
| zipf | 1000 | rayon-1 | 0.015 | 0.001 | 0.48 | 1.00 |  |
| zipf | 1000 | rayon-2 | 0.017 | 0.002 | 0.42 | 0.88 |  |
| zipf | 1000 | rayon-4 | 0.018 | 0.001 | 0.41 | 0.85 |  |
| zipf | 1000 | rayon-8 | 0.021 | 0.004 | 0.34 | 0.72 |  |
| zipf | 1000 | rayon-12 | 0.018 | 0.004 | 0.41 | 0.85 |  |
| zipf | 1000 | samplesort-1 | 0.007 | 0.000 | 1.00 | 1.00 | 2.08 |
| zipf | 1000 | samplesort-2 | 0.007 | 0.000 | 1.00 | 1.00 | 2.36 |
| zipf | 1000 | samplesort-4 | 0.007 | 0.000 | 1.01 | 1.01 | 2.45 |
| zipf | 1000 | samplesort-8 | 0.007 | 0.000 | 0.99 | 0.99 | 2.87 |
| zipf | 1000 | samplesort-12 | 0.007 | 0.000 | 1.00 | 1.00 | 2.47 |
| multimodal | 1000 | std | 0.007 | 0.000 | 1.00 |  |  |
| multimodal | 1000 | sequential | 0.007 | 0.000 | 0.99 |  |  |
| multimodal | 1000 | parallel-1 | 0.007 | 0.000 | 1.02 | 1.00 | 2.80 |
| multimodal | 1000 | parallel-2 | 0.007 | 0.000 | 1.01 | 0.99 | 2.90 |
| multimodal | 1000 | parallel-4 | 0.007 | 0.001 | 1.00 | 0.99 | 2.74 |
| multimodal | 1000 | parallel-8 | 0.007 | 0.000 | 1.00 | 0.99 | 2.88 |
| multimodal | 1000 | parallel-12 | 0.007 | 0.000 | 1.01 | 0.99 | 3.49 |
| multimodal | 1000 | rayon-1 | 0.020 | 0.004 | 0.36 | 1.00 |  |
| multimodal | 1000 | rayon-2 | 0.021 | 0.006 | 0.35 | 0.96 |  |
| multimodal | 1000 | rayon-4 | 0.020 | 0.002 | 0.37 | 1.01 |  |
| multimodal | 1000 | rayon-8 | 0.021 | 0.002 | 0.35 | 0.96 |  |
| multimodal | 1000 | rayon-12 | 0.025 | 0.004 | 0.29 | 0.80 |  |
| multimodal | 1000 | samplesort-1 | 0.007 | 0.000 | 1.00 | 1.00 | 2.75 |
| multimodal | 1000 | samplesort-2 | 0.007 | 0.000 | 1.00 | 1.00 | 2.88 |
| multimodal | 1000 | samplesort-4 | 0.007 | 0.000 | 1.01 | 1.01 | 2.75 |
| multimodal | 1000 | samplesort-8 | 0.007 | 0.002 | 1.00 | 1.00 | 2.86 |
| multimodal | 1000 | samplesort-12 | 0.007 | 0.001 | 0.98 | 0.98 | 3.37 |
| duplicates | 1000 | std | 0.003 | 0.001 | 1.00 |  |  |
| duplicates | 1000 | sequential | 0.003 | 0.001 | 0.95 |  |  |
| duplicates | 1000 | parallel-1 | 0.002 | 0.000 | 1.03 | 1.00 | 3.52 |
| duplicates | 1000 | parallel-2 | 0.002 | 0.000 | 1.03 | 1.00 | 4.37 |
| duplicates | 1000 | parallel-4 | 0.003 | 0.002 | 1.00 | 0.97 | 4.46 |
| duplicates | 1000 | parallel-8 | 0.003 | 0.000 | 1.01 | 0.98 | 4.47 |
| duplicates | 1000 | parallel-12 | 0.003 | 0.000 | 1.02 | 0.99 | 4.14 |
| duplicates | 1000 | rayon-1 | 0.009 | 0.002 | 0.29 | 1.00 |  |
| duplicates | 1000 | rayon-2 | 0.011 | 0.003 | 0.24 | 0.80 |  |
| duplicates | 1000 | rayon-4 | 0.011 | 0.002 | 0.22 | 0.76 |  |
| duplicates | 1000 | rayon-8 | 0.011 | 0.002 | 0.23 | 0.77 |  |
| duplicates | 1000 | rayon-12 | 0.010 | 0.001 | 0.25 | 0.84 |  |
| duplicates | 1000 | samplesort-1 | 0.003 | 0.001 | 0.98 | 1.00 | 3.36 |
| duplicates | 1000 | samplesort-2 | 0.003 | 0.002 | 1.01 | 1.02 | 4.28 |
| duplicates | 1000 | samplesort-4 | 0.003 | 0.000 | 1.02 | 1.03 | 4.54 |
| duplicates | 1000 | samplesort-8 | 0.003 | 0.002 | 0.97 | 0.98 | 4.27 |
| duplicates | 1000 | samplesort-12 | 0.003 | 0.002 | 0.99 | 1.01 | 4.02 |
| constant | 1000 | std | 0.001 | 0.000 | 1.00 |  |  |
| constant | 1000 | sequential | 0.001 | 0.000 | 1.03 |  |  |
| constant | 1000 | parallel-1 | 0.000 | 0.000 | 1.78 | 1.00 | 17.78 |
| constant | 1000 | parallel-2 | 0.001 | 0.000 | 1.06 | 0.60 | 12.10 |
| constant | 1000 | parallel-4 | 0.001 | 0.000 | 1.08 | 0.61 | 12.38 |
| constant | 1000 | parallel-8 | 0.001 | 0.000 | 1.09 | 0.61 | 14.77 |
| constant | 1000 | parallel-12 | 0.001 | 0.000 | 1.11 | 0.62 | 13.52 |
| constant | 1000 | rayon-1 | 0.007 | 0.001 | 0.10 | 1.00 |  |
| constant | 1000 | rayon-2 | 0.008 | 0.001 | 0.09 | 0.88 |  |
| constant | 1000 | rayon-4 | 0.008 | 0.001 | 0.09 | 0.87 |  |
| constant | 1000 | rayon-8 | 0.010 | 0.001 | 0.07 | 0.73 |  |
| constant | 1000 | rayon-12 | 0.009 | 0.001 | 0.08 | 0.82 |  |
| constant | 1000 | samplesort-1 | 0.000 | 0.000 | 1.67 | 1.00 | 16.65 |
| constant | 1000 | samplesort-2 | 0.001 | 0.000 | 1.07 | 0.64 | 12.16 |
| constant | 1000 | samplesort-4 | 0.000 | 0.000 | 1.84 | 1.10 | 21.09 |
| constant | 1000 | samplesort-8 | 0.001 | 0.000 | 1.06 | 0.64 | 14.41 |
| constant | 1000 | samplesort-12 | 0.000 | 0.000 | 1.78 | 1.07 | 21.72 |
| clusters | 1000 | std | 0.004 | 0.000 | 1.00 |  |  |
| clusters | 1000 | sequential | 0.004 | 0.000 | 0.98 |  |  |
| clusters | 1000 | parallel-1 | 0.004 | 0.000 | 1.02 | 1.00 | 2.61 |
| clusters | 1000 | parallel-2 | 0.004 | 0.000 | 1.01 | 0.99 | 2.81 |
| clusters | 1000 | parallel-4 | 0.004 | 0.000 | 1.01 | 0.99 | 3.28 |
| clusters | 1000 | parallel-8 | 0.004 | 0.000 | 0.98 | 0.97 | 2.92 |
| clusters | 1000 | parallel-12 | 0.004 | 0.000 | 1.01 | 0.99 | 3.89 |
| clusters | 1000 | rayon-1 | 0.011 | 0.001 | 0.39 | 1.00 |  |
| clusters | 1000 | rayon-2 | 0.012 | 0.001 | 0.36 | 0.92 |  |
| clusters | 1000 | rayon-4 | 0.014 | 0.001 | 0.31 | 0.79 |  |
| clusters | 1000 | rayon-8 | 0.013 | 0.002 | 0.34 | 0.86 |  |
| clusters | 1000 | rayon-12 | 0.016 | 0.003 | 0.26 | 0.66 |  |
| clusters | 1000 | samplesort-1 | 0.004 | 0.000 | 0.99 | 1.00 | 2.52 |
| clusters | 1000 | samplesort-2 | 0.004 | 0.000 | 1.00 | 1.02 | 2.78 |
| clusters | 1000 | samplesort-4 | 0.004 | 0.000 | 1.01 | 1.03 | 3.28 |
| clusters | 1000 | samplesort-8 | 0.004 | 0.000 | 0.99 | 1.00 | 2.93 |
| clusters | 1000 | samplesort-12 | 0.004 | 0.000 | 1.00 | 1.01 | 3.85 |
| sorted | 1000 | std | 0.000 | 0.000 | 1.00 |  |  |
| sorted | 1000 | sequential | 0.000 | 0.000 | 1.01 |  |  |
| sorted | 1000 | parallel-1 | 0.000 | 0.000 | 1.09 | 1.00 | 17.84 |
| sorted | 1000 | parallel-2 | 0.000 | 0.000 | 1.17 | 1.07 | 21.55 |
| sorted | 1000 | parallel-4 | 0.001 | 0.000 | 0.80 | 0.73 | 15.68 |
| sorted | 1000 | parallel-8 | 0.001 | 0.000 | 0.69 | 0.63 | 15.50 |
| sorted | 1000 | parallel-12 | 0.000 | 0.000 | 1.19 | 1.09 | 24.41 |
| sorted | 1000 | rayon-1 | 0.008 | 0.001 | 0.06 | 1.00 |  |
| sorted | 1000 | rayon-2 | 0.009 | 0.001 | 0.05 | 0.88 |  |
| sorted | 1000 | rayon-4 | 0.009 | 0.001 | 0.05 | 0.83 |  |
| sorted | 1000 | rayon-8 | 0.010 | 0.002 | 0.04 | 0.73 |  |
| sorted | 1000 | rayon-12 | 0.010 | 0.002 | 0.05 | 0.80 |  |
| sorted | 1000 | samplesort-1 | 0.001 | 0.000 | 0.82 | 1.00 | 13.37 |
| sorted | 1000 | samplesort-2 | 0.001 | 0.000 | 0.82 | 1.01 | 15.25 |
| sorted | 1000 | samplesort-4 | 0.000 | 0.000 | 1.14 | 1.39 | 22.43 |
| sorted | 1000 | samplesort-8 | 0.001 | 0.000 | 0.68 | 0.83 | 15.27 |
| sorted | 1000 | samplesort-12 | 0.001 | 0.000 | 0.68 | 0.84 | 14.07 |
| reverse | 1000 | std | 0.001 | 0.000 | 1.00 |  |  |
| reverse | 1000 | sequential | 0.001 | 0.000 | 1.16 |  |  |
| reverse | 1000 | parallel-1 | 0.001 | 0.000 | 1.37 | 1.00 | 14.18 |
| reverse | 1000 | parallel-2 | 0.001 | 0.000 | 1.04 | 0.76 | 12.06 |
| reverse | 1000 | parallel-4 | 0.001 | 0.000 | 0.88 | 0.64 | 11.03 |
| reverse | 1000 | parallel-8 | 0.001 | 0.000 | 0.81 | 0.59 | 9.93 |
| reverse | 1000 | parallel-12 | 0.001 | 0.000 | 0.85 | 0.62 | 11.04 |
| reverse | 1000 | rayon-1 | 0.008 | 0.001 | 0.10 | 1.00 |  |
| reverse | 1000 | rayon-2 | 0.009 | 0.001 | 0.09 | 0.89 |  |
| reverse | 1000 | rayon-4 | 0.010 | 0.001 | 0.08 | 0.83 |  |
| reverse | 1000 | rayon-8 | 0.009 | 0.000 | 0.08 | 0.84 |  |
| reverse | 1000 | rayon-12 | 0.010 | 0.001 | 0.08 | 0.79 |  |
| reverse | 1000 | samplesort-1 | 0.001 | 0.000 | 0.82 | 1.00 | 8.51 |
| reverse | 1000 | samplesort-2 | 0.001 | 0.000 | 0.81 | 0.99 | 9.47 |
| reverse | 1000 | samplesort-4 | 0.001 | 0.000 | 1.41 | 1.72 | 17.65 |
| reverse | 1000 | samplesort-8 | 0.001 | 0.000 | 0.81 | 0.99 | 9.99 |
| reverse | 1000 | samplesort-12 | 0.001 | 0.000 | 0.81 | 0.99 | 10.55 |
| uniform | 10000 | std | 0.127 | 0.009 | 1.00 |  |  |
| uniform | 10000 | sequential | 0.127 | 0.006 | 1.00 |  |  |
| uniform | 10000 | parallel-1 | 0.125 | 0.020 | 1.01 | 1.00 | 2.16 |
| uniform | 10000 | parallel-2 | 0.128 | 0.037 | 0.99 | 0.98 | 1.30 |
| uniform | 10000 | parallel-4 | 0.126 | 0.008 | 1.01 | 1.00 | 1.03 |
| uniform | 10000 | parallel-8 | 0.138 | 0.034 | 0.92 | 0.91 | 1.00 |
| uniform | 10000 | parallel-12 | 0.125 | 0.013 | 1.02 | 1.01 | 1.14 |
| uniform | 10000 | rayon-1 | 0.271 | 0.043 | 0.47 | 1.00 |  |
| uniform | 10000 | rayon-2 | 0.166 | 0.067 | 0.76 | 1.63 |  |
| uniform | 10000 | rayon-4 | 0.130 | 0.008 | 0.97 | 2.08 |  |
| uniform | 10000 | rayon-8 | 0.138 | 0.029 | 0.92 | 1.97 |  |
| uniform | 10000 | rayon-12 | 0.143 | 0.060 | 0.89 | 1.90 |  |
| uniform | 10000 | samplesort-1 | 0.129 | 0.007 | 0.98 | 1.00 | 2.10 |
| uniform | 10000 | samplesort-2 | 0.125 | 0.056 | 1.01 | 1.03 | 1.33 |
| uniform | 10000 | samplesort-4 | 0.124 | 0.009 | 1.02 | 1.04 | 1.05 |
| uniform | 10000 | samplesort-8 | 0.125 | 0.049 | 1.01 | 1.03 | 1.10 |
| uniform | 10000 | samplesort-12 | 0.129 | 0.032 | 0.98 | 1.00 | 1.11 |
| log-uniform | 10000 | std | 0.130 | 0.070 | 1.00 |  |  |
| log-uniform | 10000 | sequential | 0.128 | 0.076 | 1.02 |  |  |
| log-uniform | 10000 | parallel-1 | 0.122 | 0.058 | 1.07 | 1.00 | 2.05 |
| log-uniform | 10000 | parallel-2 | 0.139 | 0.069 | 0.94 | 0.88 | 1.09 |
| log-uniform | 10000 | parallel-4 | 0.125 | 0.062 | 1.04 | 0.98 | 1.07 |
| log-uniform | 10000 | parallel-8 | 0.130 | 0.080 | 1.00 | 0.94 | 1.16 |
| log-uniform | 10000 | parallel-12 | 0.123 | 0.061 | 1.05 | 0.99 | 1.05 |
| log-uniform | 10000 | rayon-1 | 0.250 | 0.009 | 0.52 | 1.00 |  |
| log-uniform | 10000 | rayon-2 | 0.151 | 0.008 | 0.86 | 1.66 |  |
| log-uniform | 10000 | rayon-4 | 0.134 | 0.012 | 0.97 | 1.87 |  |
| log-uniform | 10000 | rayon-8 | 0.151 | 0.036 | 0.86 | 1.65 |  |
| log-uniform | 10000 | rayon-12 | 0.129 | 0.015 | 1.00 | 1.93 |  |
| log-uniform | 10000 | samplesort-1 | 0.138 | 0.070 | 0.94 | 1.00 | 1.81 |
| log-uniform | 10000 | samplesort-2 | 0.130 | 0.079 | 1.00 | 1.06 | 1.16 |
| log-uniform | 10000 | samplesort-4 | 0.124 | 0.078 | 1.05 | 1.12 | 1.08 |
| log-uniform | 10000 | samplesort-8 | 0.130 | 0.073 | 1.00 | 1.06 | 1.16 |
| log-uniform | 10000 | samplesort-12 | 0.127 | 0.061 | 1.02 | 1.09 | 1.02 |
| normal | 10000 | std | 0.120 | 0.003 | 1.00 |  |  |
| normal | 10000 | sequential | 0.121 | 0.005 | 0.99 |  |  |
| normal | 10000 | parallel-1 | 0.118 | 0.002 | 1.01 | 1.00 | 2.05 |
| normal | 10000 | parallel-2 | 0.118 | 0.003 | 1.01 | 1.00 | 1.29 |
| normal | 10000 | parallel-4 | 0.121 | 0.005 | 0.99 | 0.98 | 1.15 |
| normal | 10000 | parallel-8 | 0.120 | 0.005 | 1.00 | 0.99 | 1.10 |
| normal | 10000 | parallel-12 | 0.119 | 0.003 | 1.01 | 1.00 | 1.22 |
| normal | 10000 | rayon-1 | 0.242 | 0.010 | 0.49 | 1.00 |  |
| normal | 10000 | rayon-2 | 0.153 | 0.002 | 0.78 | 1.58 |  |
| normal | 10000 | rayon-4 | 0.139 | 0.005 | 0.86 | 1.74 |  |
| normal | 10000 | rayon-8 | 0.132 | 0.004 | 0.90 | 1.83 |  |
| normal | 10000 | rayon-12 | 0.145 | 0.024 | 0.83 | 1.67 |  |
| normal | 10000 | samplesort-1 | 0.120 | 0.003 | 1.00 | 1.00 | 2.01 |
| normal | 10000 | samplesort-2 | 0.119 | 0.003 | 1.01 | 1.01 | 1.29 |
| normal | 10000 | samplesort-4 | 0.119 | 0.002 | 1.01 | 1.01 | 1.17 |
| normal | 10000 | samplesort-8 | 0.122 | 0.004 | 0.98 | 0.99 | 1.08 |
| normal | 10000 | samplesort-12 | 0.120 | 0.007 | 1.00 | 1.00 | 1.21 |
| lognormal | 10000 | std | 0.121 | 0.058 | 1.00 |  |  |
| lognormal | 10000 | sequential | 0.121 | 0.005 | 1.00 |  |  |
| lognormal | 10000 | parallel-1 | 0.118 | 0.004 | 1.03 | 1.00 | 2.06 |
| lognormal | 10000 | parallel-2 | 0.119 | 0.002 | 1.02 | 0.99 | 1.19 |
| lognormal | 10000 | parallel-4 | 0.120 | 0.013 | 1.01 | 0.98 | 0.97 |
| lognormal | 10000 | parallel-8 | 0.120 | 0.006 | 1.01 | 0.98 | 1.02 |
| lognormal | 10000 | parallel-12 | 0.119 | 0.004 | 1.02 | 0.99 | 0.87 |
| lognormal | 10000 | rayon-1 | 0.243 | 0.017 | 0.50 | 1.00 |  |
| lognormal | 10000 | rayon-2 | 0.141 | 0.007 | 0.86 | 1.72 |  |
| lognormal | 10000 | rayon-4 | 0.116 | 0.004 | 1.04 | 2.09 |  |
| lognormal | 10000 | rayon-8 | 0.123 | 0.018 | 0.99 | 1.98 |  |
| lognormal | 10000 | rayon-12 | 0.104 | 0.013 | 1.17 | 2.34 |  |
| lognormal | 10000 | samplesort-1 | 0.120 | 0.018 | 1.01 | 1.00 | 2.03 |
| lognormal | 10000 | samplesort-2 | 0.121 | 0.006 | 1.01 | 1.00 | 1.17 |
| lognormal | 10000 | samplesort-4 | 0.123 | 0.006 | 0.99 | 0.97 | 0.94 |
| lognormal | 10000 | samplesort-8 | 0.123 | 0.002 | 0.99 | 0.98 | 1.00 |
| lognormal | 10000 | samplesort-12 | 0.118 | 0.002 | 1.03 | 1.01 | 0.88 |
| exponential | 10000 | std | 0.126 | 0.061 | 1.00 |  |  |
| exponential | 10000 | sequential | 0.124 | 0.004 | 1.02 |  |  |
| exponential | 10000 | parallel-1 | 0.126 | 0.061 | 1.00 | 1.00 | 2.03 |
| exponential | 10000 | parallel-2 | 0.124 | 0.073 | 1.02 | 1.02 | 1.13 |
| exponential | 10000 | parallel-4 | 0.130 | 0.012 | 0.97 | 0.97 | 0.98 |
| exponential | 10000 | parallel-8 | 0.130 | 0.077 | 0.98 | 0.97 | 0.90 |
| exponential | 10000 | parallel-12 | 0.124 | 0.006 | 1.02 | 1.02 | 1.00 |
| exponential | 10000 | rayon-1 | 0.256 | 0.011 | 0.49 | 1.00 |  |
| exponential | 10000 | rayon-2 | 0.140 | 0.007 | 0.90 | 1.83 |  |
| exponential | 10000 | rayon-4 | 0.127 | 0.030 | 0.99 | 2.02 |  |
| exponential | 10000 | rayon-8 | 0.117 | 0.036 | 1.08 | 2.20 |  |
| exponential | 10000 | rayon-12 | 0.124 | 0.020 | 1.02 | 2.08 |  |
| exponential | 10000 | samplesort-1 | 0.131 | 0.045 | 0.97 | 1.00 | 1.96 |
| exponential | 10000 | samplesort-2 | 0.126 | 0.021 | 1.00 | 1.03 | 1.11 |
| exponential | 10000 | samplesort-4 | 0.125 | 0.007 | 1.02 | 1.05 | 1.02 |
| exponential | 10000 | samplesort-8 | 0.131 | 0.079 | 0.97 | 1.00 | 0.89 |
| exponential | 10000 | samplesort-12 | 0.126 | 0.060 | 1.00 | 1.04 | 0.98 |
| pareto | 10000 | std | 0.035 | 0.001 | 1.00 |  |  |
| pareto | 10000 | sequential | 0.035 | 0.001 | 0.99 |  |  |
| pareto | 10000 | parallel-1 | 0.035 | 0.001 | 1.00 | 1.00 | 2.05 |
| pareto | 10000 | parallel-2 | 0.034 | 0.001 | 1.01 | 1.01 | 1.95 |
| pareto | 10000 | parallel-4 | 0.035 | 0.003 | 1.00 | 0.99 | 1.95 |
| pareto | 10000 | parallel-8 | 0.035 | 0.002 | 1.00 | 1.00 | 2.11 |
| pareto | 10000 | parallel-12 | 0.035 | 0.001 | 1.00 | 1.00 | 2.37 |
| pareto | 10000 | rayon-1 | 0.071 | 0.004 | 0.49 | 1.00 |  |
| pareto | 10000 | rayon-2 | 0.067 | 0.003 | 0.52 | 1.06 |  |
| pareto | 10000 | rayon-4 | 0.068 | 0.002 | 0.51 | 1.04 |  |
| pareto | 10000 | rayon-8 | 0.073 | 0.003 | 0.47 | 0.97 |  |
| pareto | 10000 | rayon-12 | 0.082 | 0.010 | 0.42 | 0.86 |  |
| pareto | 10000 | samplesort-1 | 0.035 | 0.001 | 1.00 | 1.00 | 2.04 |
| pareto | 10000 | samplesort-2 | 0.035 | 0.001 | 1.01 | 1.01 | 1.94 |
| pareto | 10000 | samplesort-4 | 0.034 | 0.001 | 1.01 | 1.02 | 1.99 |
| pareto | 10000 | samplesort-8 | 0.035 | 0.002 | 0.98 | 0.99 | 2.07 |
| pareto | 10000 | samplesort-12 | 0.035 | 0.001 | 1.00 | 1.00 | 2.37 |
| zipf | 10000 | std | 0.161 | 0.005 | 1.00 |  |  |
| zipf | 10000 | sequential | 0.161 | 0.044 | 1.00 |  |  |
| zipf | 10000 | parallel-1 | 0.161 | 0.044 | 1.00 | 1.00 | 1.21 |
| zipf | 10000 | parallel-2 | 0.161 | 0.050 | 1.00 | 1.00 | 0.75 |
| zipf | 10000 | parallel-4 | 0.161 | 0.051 | 1.00 | 1.00 | 0.55 |
| zipf | 10000 | parallel-8 | 0.162 | 0.052 | 0.99 | 0.99 | 0.78 |
| zipf | 10000 | parallel-12 | 0.159 | 0.043 | 1.02 | 1.02 | 0.75 |
| zipf | 10000 | rayon-1 | 0.195 | 0.009 | 0.83 | 1.00 |  |
| zipf | 10000 | rayon-2 | 0.121 | 0.004 | 1.33 | 1.61 |  |
| zipf | 10000 | rayon-4 | 0.088 | 0.004 | 1.82 | 2.20 |  |
| zipf | 10000 | rayon-8 | 0.127 | 0.016 | 1.27 | 1.53 |  |
| zipf | 10000 | rayon-12 | 0.118 | 0.017 | 1.36 | 1.64 |  |
| zipf | 10000 | samplesort-1 | 0.164 | 0.046 | 0.98 | 1.00 | 1.18 |
| zipf | 10000 | samplesort-2 | 0.161 | 0.045 | 1.00 | 1.02 | 0.75 |
| zipf | 10000 | samplesort-4 | 0.162 | 0.045 | 1.00 | 1.02 | 0.55 |
| zipf | 10000 | samplesort-8 | 0.161 | 0.033 | 1.00 | 1.02 | 0.79 |
| zipf | 10000 | samplesort-12 | 0.160 | 0.042 | 1.00 | 1.02 | 0.74 |
| multimodal | 10000 | std | 0.168 | 0.057 | 1.00 |  |  |
| multimodal | 10000 | sequential | 0.173 | 0.009 | 0.97 |  |  |
| multimodal | 10000 | parallel-1 | 0.171 | 0.044 | 0.98 | 1.00 | 1.07 |
| multimodal | 10000 | parallel-2 | 0.169 | 0.022 | 0.99 | 1.01 | 0.65 |
| multimodal | 10000 | parallel-4 | 0.159 | 0.066 | 1.05 | 1.07 | 0.51 |
| multimodal | 10000 | parallel-8 | 0.170 | 0.065 | 0.99 | 1.00 | 0.59 |
| multimodal | 10000 | parallel-12 | 0.173 | 0.022 | 0.97 | 0.99 | 0.59 |
| multimodal | 10000 | rayon-1 | 0.182 | 0.024 | 0.92 | 1.00 |  |
| multimodal | 10000 | rayon-2 | 0.110 | 0.019 | 1.52 | 1.65 |  |
| multimodal | 10000 | rayon-4 | 0.081 | 0.032 | 2.07 | 2.25 |  |
| multimodal | 10000 | rayon-8 | 0.101 | 0.010 | 1.67 | 1.81 |  |
| multimodal | 10000 | rayon-12 | 0.102 | 0.028 | 1.65 | 1.79 |  |
| multimodal | 10000 | samplesort-1 | 0.135 | 0.068 | 1.24 | 1.00 | 1.35 |
| multimodal | 10000 | samplesort-2 | 0.170 | 0.063 | 0.99 | 0.79 | 0.65 |
| multimodal | 10000 | samplesort-4 | 0.167 | 0.068 | 1.01 | 0.81 | 0.49 |
| multimodal | 10000 | samplesort-8 | 0.169 | 0.023 | 1.00 | 0.80 | 0.60 |
| multimodal | 10000 | samplesort-12 | 0.164 | 0.060 | 1.02 | 0.82 | 0.62 |
| duplicates | 10000 | std | 0.033 | 0.009 | 1.00 |  |  |
| duplicates | 10000 | sequential | 0.031 | 0.009 | 1.03 |  |  |
| duplicates | 10000 | parallel-1 | 0.032 | 0.011 | 1.01 | 1.00 | 1.54 |
| duplicates | 10000 | parallel-2 | 0.031 | 0.010 | 1.05 | 1.04 | 1.94 |
| duplicates | 10000 | parallel-4 | 0.031 | 0.009 | 1.06 | 1.05 | 1.84 |
| duplicates | 10000 | parallel-8 | 0.031 | 0.017 | 1.04 | 1.02 | 1.95 |
| duplicates | 10000 | parallel-12 | 0.032 | 0.003 | 1.03 | 1.01 | 2.20 |
| duplicates | 10000 | rayon-1 | 0.050 | 0.008 | 0.66 | 1.00 |  |
| duplicates | 10000 | rayon-2 | 0.060 | 0.005 | 0.54 | 0.83 |  |
| duplicates | 10000 | rayon-4 | 0.056 | 0.010 | 0.58 | 0.88 |  |
| duplicates | 10000 | rayon-8 | 0.061 | 0.006 | 0.53 | 0.81 |  |
| duplicates | 10000 | rayon-12 | 0.070 | 0.006 | 0.47 | 0.71 |  |
| duplicates | 10000 | samplesort-1 | 0.029 | 0.010 | 1.10 | 1.00 | 1.68 |
| duplicates | 10000 | samplesort-2 | 0.032 | 0.003 | 1.01 | 0.92 | 1.87 |
| duplicates | 10000 | samplesort-4 | 0.030 | 0.011 | 1.07 | 0.97 | 1.85 |
| duplicates | 10000 | samplesort-8 | 0.029 | 0.011 | 1.11 | 1.01 | 2.09 |
| duplicates | 10000 | samplesort-12 | 0.031 | 0.009 | 1.06 | 0.96 | 2.28 |
| constant | 10000 | std | 0.004 | 0.000 | 1.00 |  |  |
| constant | 10000 | sequential | 0.004 | 0.000 | 0.98 |  |  |
| constant | 10000 | parallel-1 | 0.004 | 0.000 | 1.01 | 1.00 | 3.35 |
| constant | 10000 | parallel-2 | 0.004 | 0.000 | 1.01 | 1.00 | 3.46 |
| constant | 10000 | parallel-4 | 0.004 | 0.000 | 1.00 | 0.99 | 3.61 |
| constant | 10000 | parallel-8 | 0.004 | 0.000 | 1.00 | 0.99 | 3.74 |
| constant | 10000 | parallel-12 | 0.004 | 0.000 | 1.01 | 1.00 | 3.74 |
| constant | 10000 | rayon-1 | 0.012 | 0.000 | 0.30 | 1.00 |  |
| constant | 10000 | rayon-2 | 0.013 | 0.000 | 0.29 | 0.97 |  |
| constant | 10000 | rayon-4 | 0.013 | 0.000 | 0.28 | 0.92 |  |
| constant | 10000 | rayon-8 | 0.014 | 0.000 | 0.27 | 0.89 |  |
| constant | 10000 | rayon-12 | 0.014 | 0.001 | 0.27 | 0.89 |  |
| constant | 10000 | samplesort-1 | 0.004 | 0.000 | 1.00 | 1.00 | 3.30 |
| constant | 10000 | samplesort-2 | 0.004 | 0.000 | 1.00 | 1.01 | 3.44 |
| constant | 10000 | samplesort-4 | 0.004 | 0.000 | 1.01 | 1.01 | 3.63 |
| constant | 10000 | samplesort-8 | 0.004 | 0.000 | 0.97 | 0.97 | 3.62 |
| constant | 10000 | samplesort-12 | 0.004 | 0.000 | 1.01 | 1.01 | 3.74 |
| clusters | 10000 | std | 0.048 | 0.010 | 1.00 |  |  |
| clusters | 10000 | sequential | 0.048 | 0.003 | 0.99 |  |  |
| clusters | 10000 | parallel-1 | 0.046 | 0.001 | 1.03 | 1.00 | 2.29 |
| clusters | 10000 | parallel-2 | 0.047 | 0.002 | 1.01 | 0.98 | 1.77 |
| clusters | 10000 | parallel-4 | 0.047 | 0.003 | 1.02 | 0.98 | 2.17 |
| clusters | 10000 | parallel-8 | 0.048 | 0.007 | 1.00 | 0.97 | 2.30 |
| clusters | 10000 | parallel-12 | 0.047 | 0.001 | 1.02 | 0.99 | 2.18 |
| clusters | 10000 | rayon-1 | 0.106 | 0.006 | 0.45 | 1.00 |  |
| clusters | 10000 | rayon-2 | 0.084 | 0.006 | 0.57 | 1.26 |  |
| clusters | 10000 | rayon-4 | 0.102 | 0.015 | 0.47 | 1.04 |  |
| clusters | 10000 | rayon-8 | 0.110 | 0.028 | 0.44 | 0.96 |  |
| clusters | 10000 | rayon-12 | 0.102 | 0.010 | 0.47 | 1.04 |  |
| clusters | 10000 | samplesort-1 | 0.048 | 0.004 | 1.00 | 1.00 | 2.21 |
| clusters | 10000 | samplesort-2 | 0.049 | 0.011 | 0.98 | 0.98 | 1.71 |
| clusters | 10000 | samplesort-4 | 0.048 | 0.010 | 1.00 | 1.00 | 2.13 |
| clusters | 10000 | samplesort-8 | 0.048 | 0.004 | 1.00 | 1.00 | 2.30 |
| clusters | 10000 | samplesort-12 | 0.049 | 0.004 | 0.97 | 0.97 | 2.08 |
| sorted | 10000 | std | 0.005 | 0.003 | 1.00 |  |  |
| sorted | 10000 | sequential | 0.006 | 0.003 | 0.87 |  |  |
| sorted | 10000 | parallel-1 | 0.005 | 0.002 | 1.07 | 1.00 | 3.22 |
| sorted | 10000 | parallel-2 | 0.005 | 0.003 | 1.21 | 1.13 | 4.78 |
| sorted | 10000 | parallel-4 | 0.006 | 0.003 | 0.85 | 0.79 | 2.95 |
| sorted | 10000 | parallel-8 | 0.006 | 0.003 | 0.96 | 0.90 | 3.39 |
| sorted | 10000 | parallel-12 | 0.005 | 0.003 | 1.04 | 0.97 | 4.07 |
| sorted | 10000 | rayon-1 | 0.016 | 0.005 | 0.33 | 1.00 |  |
| sorted | 10000 | rayon-2 | 0.022 | 0.011 | 0.25 | 0.76 |  |
| sorted | 10000 | rayon-4 | 0.019 | 0.004 | 0.29 | 0.86 |  |
| sorted | 10000 | rayon-8 | 0.019 | 0.004 | 0.28 | 0.86 |  |
| sorted | 10000 | rayon-12 | 0.021 | 0.002 | 0.26 | 0.77 |  |
| sorted | 10000 | samplesort-1 | 0.007 | 0.000 | 0.80 | 1.00 | 2.40 |
| sorted | 10000 | samplesort-2 | 0.007 | 0.003 | 0.76 | 0.95 | 3.01 |
| sorted | 10000 | samplesort-4 | 0.004 | 0.003 | 1.30 | 1.63 | 4.53 |
| sorted | 10000 | samplesort-8 | 0.006 | 0.003 | 0.91 | 1.15 | 3.22 |
| sorted | 10000 | samplesort-12 | 0.006 | 0.002 | 0.90 | 1.12 | 3.51 |
| reverse | 10000 | std | 0.009 | 0.004 | 1.00 |  |  |
| reverse | 10000 | sequential | 0.010 | 0.004 | 0.92 |  |  |
| reverse | 10000 | parallel-1 | 0.008 | 0.004 | 1.16 | 1.00 | 2.78 |
| reverse | 10000 | parallel-2 | 0.010 | 0.004 | 0.92 | 0.79 | 2.28 |
| reverse | 10000 | parallel-4 | 0.006 | 0.004 | 1.48 | 1.27 | 3.65 |
| reverse | 10000 | parallel-8 | 0.010 | 0.003 | 0.91 | 0.78 | 2.14 |
| reverse | 10000 | parallel-12 | 0.008 | 0.004 | 1.16 | 0.99 | 3.07 |
| reverse | 10000 | rayon-1 | 0.022 | 0.003 | 0.42 | 1.00 |  |
| reverse | 10000 | rayon-2 | 0.022 | 0.001 | 0.40 | 0.97 |  |
| reverse | 10000 | rayon-4 | 0.022 | 0.002 | 0.41 | 0.97 |  |
| reverse | 10000 | rayon-8 | 0.021 | 0.001 | 0.42 | 1.01 |  |
| reverse | 10000 | rayon-12 | 0.024 | 0.002 | 0.38 | 0.90 |  |
| reverse | 10000 | samplesort-1 | 0.008 | 0.004 | 1.17 | 1.00 | 2.81 |
| reverse | 10000 | samplesort-2 | 0.006 | 0.004 | 1.47 | 1.26 | 3.64 |
| reverse | 10000 | samplesort-4 | 0.010 | 0.000 | 0.93 | 0.79 | 2.28 |
| reverse | 10000 | samplesort-8 | 0.010 | 0.004 | 0.94 | 0.80 | 2.21 |
| reverse | 10000 | samplesort-12 | 0.008 | 0.004 | 1.15 | 0.98 | 3.05 |
| uniform | 100000 | std | 1.540 | 0.134 | 1.00 |  |  |
| uniform | 100000 | sequential | 1.652 | 0.579 | 0.93 |  |  |
| uniform | 100000 | parallel-1 | 1.660 | 0.601 | 0.93 | 1.00 | 1.67 |
| uniform | 100000 | parallel-2 | 1.659 | 0.346 | 0.93 | 1.00 | 0.93 |
| uniform | 100000 | parallel-4 | 1.556 | 0.132 | 0.99 | 1.07 | 0.62 |
| uniform | 100000 | parallel-8 | 1.611 | 0.283 | 0.96 | 1.03 | 0.52 |
| uniform | 100000 | parallel-12 | 1.554 | 0.149 | 0.99 | 1.07 | 0.44 |
| uniform | 100000 | rayon-1 | 2.780 | 0.732 | 0.55 | 1.00 |  |
| uniform | 100000 | rayon-2 | 1.546 | 0.050 | 1.00 | 1.80 |  |
| uniform | 100000 | rayon-4 | 0.972 | 0.088 | 1.58 | 2.86 |  |
| uniform | 100000 | rayon-8 | 0.837 | 0.136 | 1.84 | 3.32 |  |
| uniform | 100000 | rayon-12 | 0.689 | 0.082 | 2.24 | 4.04 |  |
| uniform | 100000 | samplesort-1 | 1.543 | 0.172 | 1.00 | 1.00 | 1.80 |
| uniform | 100000 | samplesort-2 | 1.587 | 0.080 | 0.97 | 0.97 | 0.97 |
| uniform | 100000 | samplesort-4 | 1.594 | 0.263 | 0.97 | 0.97 | 0.61 |
| uniform | 100000 | samplesort-8 | 1.554 | 0.538 | 0.99 | 0.99 | 0.54 |
| uniform | 100000 | samplesort-12 | 1.574 | 0.130 | 0.98 | 0.98 | 0.44 |
| log-uniform | 100000 | std | 1.562 | 0.042 | 1.00 |  |  |
| log-uniform | 100000 | sequential | 1.537 | 0.049 | 1.02 |  |  |
| log-uniform | 100000 | parallel-1 | 1.545 | 0.043 | 1.01 | 1.00 | 1.79 |
| log-uniform | 100000 | parallel-2 | 1.532 | 0.044 | 1.02 | 1.01 | 0.97 |
| log-uniform | 100000 | parallel-4 | 1.547 | 0.039 | 1.01 | 1.00 | 0.65 |
| log-uniform | 100000 | parallel-8 | 1.557 | 0.094 | 1.00 | 0.99 | 0.46 |
| log-uniform | 100000 | parallel-12 | 1.555 | 0.026 | 1.00 | 0.99 | 0.49 |
| log-uniform | 100000 | rayon-1 | 2.770 | 0.081 | 0.56 | 1.00 |  |
| log-uniform | 100000 | rayon-2 | 1.482 | 0.086 | 1.05 | 1.87 |  |
| log-uniform | 100000 | rayon-4 | 1.002 | 0.044 | 1.56 | 2.76 |  |
| log-uniform | 100000 | rayon-8 | 0.721 | 0.051 | 2.17 | 3.84 |  |
| log-uniform | 100000 | rayon-12 | 0.757 | 0.150 | 2.06 | 3.66 |  |
| log-uniform | 100000 | samplesort-1 | 1.586 | 0.275 | 0.99 | 1.00 | 1.75 |
| log-uniform | 100000 | samplesort-2 | 1.544 | 0.045 | 1.01 | 1.03 | 0.96 |
| log-uniform | 100000 | samplesort-4 | 1.541 | 0.059 | 1.01 | 1.03 | 0.65 |
| log-uniform | 100000 | samplesort-8 | 1.541 | 0.056 | 1.01 | 1.03 | 0.47 |
| log-uniform | 100000 | samplesort-12 | 1.545 | 0.034 | 1.01 | 1.03 | 0.49 |
| normal | 100000 | std | 1.624 | 0.108 | 1.00 |  |  |
| normal | 100000 | sequential | 1.561 | 0.191 | 1.04 |  |  |
| normal | 100000 | parallel-1 | 1.610 | 0.150 | 1.01 | 1.00 | 1.78 |
| normal | 100000 | parallel-2 | 1.595 | 0.117 | 1.02 | 1.01 | 1.04 |
| normal | 100000 | parallel-4 | 1.575 | 0.111 | 1.03 | 1.02 | 0.68 |
| normal | 100000 | parallel-8 | 1.594 | 0.138 | 1.02 | 1.01 | 0.48 |
| normal | 100000 | parallel-12 | 1.622 | 0.150 | 1.00 | 0.99 | 0.46 |
| normal | 100000 | rayon-1 | 2.873 | 0.157 | 0.57 | 1.00 |  |
| normal | 100000 | rayon-2 | 1.666 | 0.121 | 0.97 | 1.72 |  |
| normal | 100000 | rayon-4 | 1.066 | 0.059 | 1.52 | 2.70 |  |
| normal | 100000 | rayon-8 | 0.772 | 0.094 | 2.10 | 3.72 |  |
| normal | 100000 | rayon-12 | 0.742 | 0.122 | 2.19 | 3.87 |  |
| normal | 100000 | samplesort-1 | 1.636 | 0.119 | 0.99 | 1.00 | 1.76 |
| normal | 100000 | samplesort-2 | 1.576 | 0.160 | 1.03 | 1.04 | 1.06 |
| normal | 100000 | samplesort-4 | 1.574 | 0.557 | 1.03 | 1.04 | 0.68 |
| normal | 100000 | samplesort-8 | 1.605 | 0.749 | 1.01 | 1.02 | 0.48 |
| normal | 100000 | samplesort-12 | 1.587 | 0.153 | 1.02 | 1.03 | 0.47 |
| lognormal | 100000 | std | 2.022 | 0.640 | 1.00 |  |  |
| lognormal | 100000 | sequential | 1.806 | 0.688 | 1.12 |  |  |
| lognormal | 100000 | parallel-1 | 1.729 | 0.601 | 1.17 | 1.00 | 1.64 |
| lognormal | 100000 | parallel-2 | 1.748 | 0.848 | 1.16 | 0.99 | 0.95 |
| lognormal | 100000 | parallel-4 | 2.261 | 0.879 | 0.89 | 0.76 | 0.50 |
| lognormal | 100000 | parallel-8 | 1.873 | 0.882 | 1.08 | 0.92 | 0.42 |
| lognormal | 100000 | parallel-12 | 1.993 | 0.796 | 1.01 | 0.87 | 0.38 |
| lognormal | 100000 | rayon-1 | 2.837 | 0.185 | 0.71 | 1.00 |  |
| lognormal | 100000 | rayon-2 | 1.668 | 0.112 | 1.21 | 1.70 |  |
| lognormal | 100000 | rayon-4 | 1.128 | 0.037 | 1.79 | 2.52 |  |
| lognormal | 100000 | rayon-8 | 0.785 | 0.107 | 2.58 | 3.61 |  |
| lognormal | 100000 | rayon-12 | 0.748 | 0.169 | 2.70 | 3.79 |  |
| lognormal | 100000 | samplesort-1 | 1.975 | 0.815 | 1.02 | 1.00 | 1.44 |
| lognormal | 100000 | samplesort-2 | 1.729 | 0.460 | 1.17 | 1.14 | 0.96 |
| lognormal | 100000 | samplesort-4 | 1.854 | 0.741 | 1.09 | 1.07 | 0.61 |
| lognormal | 100000 | samplesort-8 | 1.991 | 0.836 | 1.02 | 0.99 | 0.39 |
| lognormal | 100000 | samplesort-12 | 1.858 | 0.537 | 1.09 | 1.06 | 0.40 |
| exponential | 100000 | std | 1.608 | 0.344 | 1.00 |  |  |
| exponential | 100000 | sequential | 1.657 | 0.647 | 0.97 |  |  |
| exponential | 100000 | parallel-1 | 1.620 | 0.131 | 0.99 | 1.00 | 1.75 |
| exponential | 100000 | parallel-2 | 1.854 | 0.648 | 0.87 | 0.87 | 0.84 |
| exponential | 100000 | parallel-4 | 1.588 | 0.075 | 1.01 | 1.02 | 0.62 |
| exponential | 100000 | parallel-8 | 1.586 | 0.132 | 1.01 | 1.02 | 0.51 |
| exponential | 100000 | parallel-12 | 1.568 | 0.112 | 1.03 | 1.03 | 0.45 |
| exponential | 100000 | rayon-1 | 2.832 | 0.134 | 0.57 | 1.00 |  |
| exponential | 100000 | rayon-2 | 1.557 | 0.066 | 1.03 | 1.82 |  |
| exponential | 100000 | rayon-4 | 0.989 | 0.112 | 1.63 | 2.86 |  |
| exponential | 100000 | rayon-8 | 0.816 | 0.070 | 1.97 | 3.47 |  |
| exponential | 100000 | rayon-12 | 0.712 | 0.239 | 2.26 | 3.98 |  |
| exponential | 100000 | samplesort-1 | 1.648 | 0.515 | 0.98 | 1.00 | 1.72 |
| exponential | 100000 | samplesort-2 | 1.579 | 0.108 | 1.02 | 1.04 | 0.99 |
| exponential | 100000 | samplesort-4 | 1.570 | 0.145 | 1.02 | 1.05 | 0.63 |
| exponential | 100000 | samplesort-8 | 1.693 | 0.580 | 0.95 | 0.97 | 0.48 |
| exponential | 100000 | samplesort-12 | 1.595 | 0.665 | 1.01 | 1.03 | 0.45 |
| pareto | 100000 | std | 0.419 | 0.023 | 1.00 |  |  |
| pareto | 100000 | sequential | 0.422 | 0.018 | 0.99 |  |  |
| pareto | 100000 | parallel-1 | 0.407 | 0.014 | 1.03 | 1.00 | 1.75 |
| pareto | 100000 | parallel-2 | 0.419 | 0.028 | 1.00 | 0.97 | 1.82 |
| pareto | 100000 | parallel-4 | 0.414 | 0.290 | 1.01 | 0.98 | 1.83 |
| pareto | 100000 | parallel-8 | 0.418 | 0.076 | 1.00 | 0.97 | 1.81 |
| pareto | 100000 | parallel-12 | 0.408 | 0.030 | 1.03 | 1.00 | 1.85 |
| pareto | 100000 | rayon-1 | 0.713 | 0.060 | 0.59 | 1.00 |  |
| pareto | 100000 | rayon-2 | 0.764 | 0.090 | 0.55 | 0.93 |  |
| pareto | 100000 | rayon-4 | 0.758 | 0.103 | 0.55 | 0.94 |  |
| pareto | 100000 | rayon-8 | 0.757 | 0.099 | 0.55 | 0.94 |  |
| pareto | 100000 | rayon-12 | 0.755 | 0.081 | 0.56 | 0.94 |  |
| pareto | 100000 | samplesort-1 | 0.413 | 0.014 | 1.01 | 1.00 | 1.73 |
| pareto | 100000 | samplesort-2 | 0.405 | 0.017 | 1.03 | 1.02 | 1.88 |
| pareto | 100000 | samplesort-4 | 0.413 | 0.025 | 1.01 | 1.00 | 1.83 |
| pareto | 100000 | samplesort-8 | 0.415 | 0.019 | 1.01 | 1.00 | 1.83 |
| pareto | 100000 | samplesort-12 | 0.411 | 0.022 | 1.02 | 1.01 | 1.84 |
| zipf | 100000 | std | 1.155 | 0.026 | 1.00 |  |  |
| zipf | 100000 | sequential | 1.167 | 0.024 | 0.99 |  |  |
| zipf | 100000 | parallel-1 | 1.163 | 0.035 | 0.99 | 1.00 | 1.63 |
| zipf | 100000 | parallel-2 | 1.160 | 0.027 | 1.00 | 1.00 | 1.35 |
| zipf | 100000 | parallel-4 | 1.170 | 0.042 | 0.99 | 0.99 | 0.65 |
| zipf | 100000 | parallel-8 | 1.158 | 0.075 | 1.00 | 1.00 | 0.60 |
| zipf | 100000 | parallel-12 | 1.165 | 0.071 | 0.99 | 1.00 | 0.55 |
| zipf | 100000 | rayon-1 | 1.901 | 0.099 | 0.61 | 1.00 |  |
| zipf | 100000 | rayon-2 | 1.563 | 0.032 | 0.74 | 1.22 |  |
| zipf | 100000 | rayon-4 | 0.761 | 0.179 | 1.52 | 2.50 |  |
| zipf | 100000 | rayon-8 | 0.693 | 0.071 | 1.67 | 2.74 |  |
| zipf | 100000 | rayon-12 | 0.645 | 0.092 | 1.79 | 2.95 |  |
| zipf | 100000 | samplesort-1 | 1.163 | 0.021 | 0.99 | 1.00 | 1.63 |
| zipf | 100000 | samplesort-2 | 1.167 | 0.098 | 0.99 | 1.00 | 1.34 |
| zipf | 100000 | samplesort-4 | 1.167 | 0.022 | 0.99 | 1.00 | 0.65 |
| zipf | 100000 | samplesort-8 | 1.178 | 0.052 | 0.98 | 0.99 | 0.59 |
| zipf | 100000 | samplesort-12 | 1.182 | 0.067 | 0.98 | 0.98 | 0.55 |
| multimodal | 100000 | std | 1.104 | 0.527 | 1.00 |  |  |
| multimodal | 100000 | sequential | 1.080 | 0.032 | 1.02 |  |  |
| multimodal | 100000 | parallel-1 | 1.086 | 0.426 | 1.02 | 1.00 | 1.58 |
| multimodal | 100000 | parallel-2 | 1.083 | 0.226 | 1.02 | 1.00 | 1.05 |
| multimodal | 100000 | parallel-4 | 1.084 | 0.106 | 1.02 | 1.00 | 0.67 |
| multimodal | 100000 | parallel-8 | 1.068 | 0.453 | 1.03 | 1.02 | 0.58 |
| multimodal | 100000 | parallel-12 | 1.086 | 0.492 | 1.02 | 1.00 | 0.52 |
| multimodal | 100000 | rayon-1 | 1.713 | 0.604 | 0.64 | 1.00 |  |
| multimodal | 100000 | rayon-2 | 1.132 | 0.208 | 0.97 | 1.51 |  |
| multimodal | 100000 | rayon-4 | 0.721 | 0.086 | 1.53 | 2.38 |  |
| multimodal | 100000 | rayon-8 | 0.616 | 0.069 | 1.79 | 2.78 |  |
| multimodal | 100000 | rayon-12 | 0.559 | 0.102 | 1.97 | 3.06 |  |
| multimodal | 100000 | samplesort-1 | 1.099 | 0.309 | 1.00 | 1.00 | 1.56 |
| multimodal | 100000 | samplesort-2 | 1.081 | 0.422 | 1.02 | 1.02 | 1.05 |
| multimodal | 100000 | samplesort-4 | 1.078 | 0.046 | 1.02 | 1.02 | 0.67 |
| multimodal | 100000 | samplesort-8 | 1.077 | 0.450 | 1.02 | 1.02 | 0.57 |
| multimodal | 100000 | samplesort-12 | 1.085 | 0.492 | 1.02 | 1.01 | 0.52 |
| duplicates | 100000 | std | 0.245 | 0.018 | 1.00 |  |  |
| duplicates | 100000 | sequential | 0.245 | 0.073 | 1.00 |  |  |
| duplicates | 100000 | parallel-1 | 0.253 | 0.021 | 0.97 | 1.00 | 1.73 |
| duplicates | 100000 | parallel-2 | 0.253 | 0.045 | 0.97 | 1.00 | 1.65 |
| duplicates | 100000 | parallel-4 | 0.248 | 0.008 | 0.99 | 1.02 | 1.81 |
| duplicates | 100000 | parallel-8 | 0.271 | 0.018 | 0.90 | 0.93 | 1.85 |
| duplicates | 100000 | parallel-12 | 0.255 | 0.183 | 0.96 | 0.99 | 1.72 |
| duplicates | 100000 | rayon-1 | 0.439 | 0.075 | 0.56 | 1.00 |  |
| duplicates | 100000 | rayon-2 | 0.418 | 0.066 | 0.59 | 1.05 |  |
| duplicates | 100000 | rayon-4 | 0.448 | 0.049 | 0.55 | 0.98 |  |
| duplicates | 100000 | rayon-8 | 0.503 | 0.019 | 0.49 | 0.87 |  |
| duplicates | 100000 | rayon-12 | 0.438 | 0.075 | 0.56 | 1.00 |  |
| duplicates | 100000 | samplesort-1 | 0.255 | 0.024 | 0.96 | 1.00 | 1.72 |
| duplicates | 100000 | samplesort-2 | 0.261 | 0.120 | 0.94 | 0.98 | 1.60 |
| duplicates | 100000 | samplesort-4 | 0.250 | 0.054 | 0.98 | 1.02 | 1.79 |
| duplicates | 100000 | samplesort-8 | 0.252 | 0.023 | 0.97 | 1.01 | 2.00 |
| duplicates | 100000 | samplesort-12 | 0.248 | 0.007 | 0.99 | 1.03 | 1.76 |
| constant | 100000 | std | 0.061 | 0.016 | 1.00 |  |  |
| constant | 100000 | sequential | 0.067 | 0.015 | 0.91 |  |  |
| constant | 100000 | parallel-1 | 0.060 | 0.006 | 1.01 | 1.00 | 1.44 |
| constant | 100000 | parallel-2 | 0.061 | 0.009 | 0.99 | 0.98 | 1.45 |
| constant | 100000 | parallel-4 | 0.067 | 0.010 | 0.90 | 0.89 | 1.46 |
| constant | 100000 | parallel-8 | 0.066 | 0.013 | 0.92 | 0.91 | 1.44 |
| constant | 100000 | parallel-12 | 0.066 | 0.011 | 0.91 | 0.90 | 1.37 |
| constant | 100000 | rayon-1 | 0.086 | 0.011 | 0.70 | 1.00 |  |
| constant | 100000 | rayon-2 | 0.089 | 0.011 | 0.68 | 0.97 |  |
| constant | 100000 | rayon-4 | 0.098 | 0.042 | 0.62 | 0.88 |  |
| constant | 100000 | rayon-8 | 0.094 | 0.026 | 0.64 | 0.91 |  |
| constant | 100000 | rayon-12 | 0.091 | 0.034 | 0.67 | 0.95 |  |
| constant | 100000 | samplesort-1 | 0.060 | 0.011 | 1.01 | 1.00 | 1.44 |
| constant | 100000 | samplesort-2 | 0.061 | 0.003 | 0.99 | 0.97 | 1.44 |
| constant | 100000 | samplesort-4 | 0.060 | 0.004 | 1.00 | 0.99 | 1.63 |
| constant | 100000 | samplesort-8 | 0.061 | 0.021 | 0.99 | 0.98 | 1.54 |
| constant | 100000 | samplesort-12 | 0.060 | 0.017 | 1.01 | 1.00 | 1.51 |
| clusters | 100000 | std | 0.683 | 0.021 | 1.00 |  |  |
| clusters | 100000 | sequential | 0.684 | 0.016 | 1.00 |  |  |
| clusters | 100000 | parallel-1 | 0.677 | 0.033 | 1.01 | 1.00 | 1.79 |
| clusters | 100000 | parallel-2 | 0.685 | 0.057 | 1.00 | 0.99 | 1.07 |
| clusters | 100000 | parallel-4 | 0.685 | 0.054 | 1.00 | 0.99 | 1.00 |
| clusters | 100000 | parallel-8 | 0.684 | 0.015 | 1.00 | 0.99 | 0.87 |
| clusters | 100000 | parallel-12 | 0.671 | 0.015 | 1.02 | 1.01 | 0.85 |
| clusters | 100000 | rayon-1 | 1.210 | 0.071 | 0.56 | 1.00 |  |
| clusters | 100000 | rayon-2 | 0.733 | 0.035 | 0.93 | 1.65 |  |
| clusters | 100000 | rayon-4 | 0.682 | 0.092 | 1.00 | 1.77 |  |
| clusters | 100000 | rayon-8 | 0.591 | 0.111 | 1.15 | 2.05 |  |
| clusters | 100000 | rayon-12 | 0.570 | 0.086 | 1.20 | 2.12 |  |
| clusters | 100000 | samplesort-1 | 0.686 | 0.016 | 1.00 | 1.00 | 1.76 |
| clusters | 100000 | samplesort-2 | 0.674 | 0.036 | 1.01 | 1.02 | 1.09 |
| clusters | 100000 | samplesort-4 | 0.689 | 0.041 | 0.99 | 1.00 | 0.99 |
| clusters | 100000 | samplesort-8 | 0.701 | 0.039 | 0.97 | 0.98 | 0.84 |
| clusters | 100000 | samplesort-12 | 0.699 | 0.040 | 0.98 | 0.98 | 0.82 |
| sorted | 100000 | std | 0.060 | 0.002 | 1.00 |  |  |
| sorted | 100000 | sequential | 0.060 | 0.014 | 0.99 |  |  |
| sorted | 100000 | parallel-1 | 0.060 | 0.011 | 0.99 | 1.00 | 1.86 |
| sorted | 100000 | parallel-2 | 0.060 | 0.001 | 1.01 | 1.01 | 2.17 |
| sorted | 100000 | parallel-4 | 0.062 | 0.004 | 0.97 | 0.97 | 1.28 |
| sorted | 100000 | parallel-8 | 0.060 | 0.001 | 1.00 | 1.00 | 2.01 |
| sorted | 100000 | parallel-12 | 0.060 | 0.003 | 1.00 | 1.01 | 1.55 |
| sorted | 100000 | rayon-1 | 0.112 | 0.048 | 0.53 | 1.00 |  |
| sorted | 100000 | rayon-2 | 0.129 | 0.033 | 0.46 | 0.87 |  |
| sorted | 100000 | rayon-4 | 0.079 | 0.014 | 0.76 | 1.42 |  |
| sorted | 100000 | rayon-8 | 0.121 | 0.017 | 0.50 | 0.93 |  |
| sorted | 100000 | rayon-12 | 0.093 | 0.034 | 0.65 | 1.21 |  |
| sorted | 100000 | samplesort-1 | 0.060 | 0.002 | 1.00 | 1.00 | 1.87 |
| sorted | 100000 | samplesort-2 | 0.060 | 0.000 | 1.00 | 1.00 | 2.15 |
| sorted | 100000 | samplesort-4 | 0.060 | 0.003 | 1.00 | 1.00 | 1.32 |
| sorted | 100000 | samplesort-8 | 0.060 | 0.009 | 0.99 | 1.00 | 2.00 |
| sorted | 100000 | samplesort-12 | 0.060 | 0.012 | 1.00 | 1.01 | 1.55 |
| reverse | 100000 | std | 0.089 | 0.005 | 1.00 |  |  |
| reverse | 100000 | sequential | 0.084 | 0.019 | 1.06 |  |  |
| reverse | 100000 | parallel-1 | 0.086 | 0.004 | 1.04 | 1.00 | 1.89 |
| reverse | 100000 | parallel-2 | 0.090 | 0.025 | 1.00 | 0.95 | 2.01 |
| reverse | 100000 | parallel-4 | 0.085 | 0.015 | 1.05 | 1.00 | 1.93 |
| reverse | 100000 | parallel-8 | 0.085 | 0.006 | 1.05 | 1.00 | 1.78 |
| reverse | 100000 | parallel-12 | 0.087 | 0.006 | 1.03 | 0.98 | 2.17 |
| reverse | 100000 | rayon-1 | 0.162 | 0.036 | 0.55 | 1.00 |  |
| reverse | 100000 | rayon-2 | 0.180 | 0.036 | 0.50 | 0.90 |  |
| reverse | 100000 | rayon-4 | 0.164 | 0.057 | 0.54 | 0.99 |  |
| reverse | 100000 | rayon-8 | 0.152 | 0.035 | 0.59 | 1.07 |  |
| reverse | 100000 | rayon-12 | 0.189 | 0.021 | 0.47 | 0.86 |  |
| reverse | 100000 | samplesort-1 | 0.090 | 0.016 | 0.99 | 1.00 | 1.79 |
| reverse | 100000 | samplesort-2 | 0.089 | 0.005 | 1.01 | 1.02 | 2.03 |
| reverse | 100000 | samplesort-4 | 0.094 | 0.015 | 0.95 | 0.96 | 1.75 |
| reverse | 100000 | samplesort-8 | 0.097 | 0.025 | 0.93 | 0.94 | 1.57 |
| reverse | 100000 | samplesort-12 | 0.085 | 0.007 | 1.05 | 1.06 | 2.22 |
| uniform | 1000000 | std | 20.250 | 2.193 | 1.00 |  |  |
| uniform | 1000000 | sequential | 73.572 | 15.361 | 0.28 |  |  |
| uniform | 1000000 | parallel-1 | 61.856 | 4.441 | 0.33 | 1.00 | 0.52 |
| uniform | 1000000 | parallel-2 | 35.032 | 4.836 | 0.58 | 1.77 | 0.53 |
| uniform | 1000000 | parallel-4 | 21.582 | 4.621 | 0.94 | 2.87 | 0.45 |
| uniform | 1000000 | parallel-8 | 15.682 | 2.338 | 1.29 | 3.94 | 0.48 |
| uniform | 1000000 | parallel-12 | 14.404 | 2.119 | 1.41 | 4.29 | 0.47 |
| uniform | 1000000 | rayon-1 | 32.400 | 5.285 | 0.62 | 1.00 |  |
| uniform | 1000000 | rayon-2 | 18.618 | 6.518 | 1.09 | 1.74 |  |
| uniform | 1000000 | rayon-4 | 9.653 | 1.364 | 2.10 | 3.36 |  |
| uniform | 1000000 | rayon-8 | 7.491 | 0.737 | 2.70 | 4.33 |  |
| uniform | 1000000 | rayon-12 | 6.732 | 2.128 | 3.01 | 4.81 |  |
| uniform | 1000000 | samplesort-1 | 27.306 | 4.461 | 0.74 | 1.00 | 1.19 |
| uniform | 1000000 | samplesort-2 | 15.183 | 1.358 | 1.33 | 1.80 | 1.23 |
| uniform | 1000000 | samplesort-4 | 10.755 | 2.684 | 1.88 | 2.54 | 0.90 |
| uniform | 1000000 | samplesort-8 | 8.084 | 1.490 | 2.51 | 3.38 | 0.93 |
| uniform | 1000000 | samplesort-12 | 8.511 | 2.198 | 2.38 | 3.21 | 0.79 |
| log-uniform | 1000000 | all | DISTURBED | | | | |
| normal | 1000000 | all | DISTURBED | | | | |
| lognormal | 1000000 | all | DISTURBED | | | | |
| exponential | 1000000 | std | 25.176 | 2.180 | 1.00 |  |  |
| exponential | 1000000 | sequential | 68.870 | 6.981 | 0.37 |  |  |
| exponential | 1000000 | parallel-1 | 72.443 | 2.335 | 0.35 | 1.00 | 0.51 |
| exponential | 1000000 | parallel-2 | 36.835 | 3.717 | 0.68 | 1.97 | 0.59 |
| exponential | 1000000 | parallel-4 | 20.828 | 3.092 | 1.21 | 3.48 | 0.63 |
| exponential | 1000000 | parallel-8 | 16.776 | 1.766 | 1.50 | 4.32 | 0.47 |
| exponential | 1000000 | parallel-12 | 16.094 | 2.050 | 1.56 | 4.50 | 0.48 |
| exponential | 1000000 | rayon-1 | 37.034 | 7.123 | 0.68 | 1.00 |  |
| exponential | 1000000 | rayon-2 | 21.661 | 5.588 | 1.16 | 1.71 |  |
| exponential | 1000000 | rayon-4 | 13.106 | 4.175 | 1.92 | 2.83 |  |
| exponential | 1000000 | rayon-8 | 7.934 | 2.854 | 3.17 | 4.67 |  |
| exponential | 1000000 | rayon-12 | 7.650 | 2.040 | 3.29 | 4.84 |  |
| exponential | 1000000 | samplesort-1 | 29.164 | 8.202 | 0.86 | 1.00 | 1.27 |
| exponential | 1000000 | samplesort-2 | 18.546 | 7.330 | 1.36 | 1.57 | 1.17 |
| exponential | 1000000 | samplesort-4 | 10.019 | 2.454 | 2.51 | 2.91 | 1.31 |
| exponential | 1000000 | samplesort-8 | 9.505 | 1.663 | 2.65 | 3.07 | 0.83 |
| exponential | 1000000 | samplesort-12 | 9.249 | 1.518 | 2.72 | 3.15 | 0.83 |
| pareto | 1000000 | std | 4.529 | 0.259 | 1.00 |  |  |
| pareto | 1000000 | sequential | 56.526 | 5.640 | 0.08 |  |  |
| pareto | 1000000 | parallel-1 | 55.689 | 2.004 | 0.08 | 1.00 | 0.14 |
| pareto | 1000000 | parallel-2 | 31.895 | 2.308 | 0.14 | 1.75 | 0.23 |
| pareto | 1000000 | parallel-4 | 20.961 | 2.953 | 0.22 | 2.66 | 0.30 |
| pareto | 1000000 | parallel-8 | 15.345 | 1.858 | 0.30 | 3.63 | 0.44 |
| pareto | 1000000 | parallel-12 | 16.451 | 1.568 | 0.28 | 3.39 | 0.37 |
| pareto | 1000000 | rayon-1 | 8.003 | 0.427 | 0.57 | 1.00 |  |
| pareto | 1000000 | rayon-2 | 7.249 | 0.141 | 0.62 | 1.10 |  |
| pareto | 1000000 | rayon-4 | 6.337 | 0.509 | 0.71 | 1.26 |  |
| pareto | 1000000 | rayon-8 | 6.751 | 0.785 | 0.67 | 1.19 |  |
| pareto | 1000000 | rayon-12 | 6.152 | 0.742 | 0.74 | 1.30 |  |
| pareto | 1000000 | samplesort-1 | 15.940 | 1.942 | 0.28 | 1.00 | 0.50 |
| pareto | 1000000 | samplesort-2 | 9.143 | 3.578 | 0.50 | 1.74 | 0.79 |
| pareto | 1000000 | samplesort-4 | 8.291 | 2.348 | 0.55 | 1.92 | 0.76 |
| pareto | 1000000 | samplesort-8 | 6.384 | 1.417 | 0.71 | 2.50 | 1.06 |
| pareto | 1000000 | samplesort-12 | 6.015 | 0.505 | 0.75 | 2.65 | 1.02 |
| zipf | 1000000 | std | 14.580 | 2.618 | 1.00 |  |  |
| zipf | 1000000 | sequential | 98.356 | 2.460 | 0.15 |  |  |
| zipf | 1000000 | parallel-1 | 99.405 | 3.169 | 0.15 | 1.00 | 0.20 |
| zipf | 1000000 | parallel-2 | 52.426 | 1.568 | 0.28 | 1.90 | 0.31 |
| zipf | 1000000 | parallel-4 | 30.407 | 4.274 | 0.48 | 3.27 | 0.22 |
| zipf | 1000000 | parallel-8 | 22.385 | 1.206 | 0.65 | 4.44 | 0.25 |
| zipf | 1000000 | parallel-12 | 21.214 | 2.966 | 0.69 | 4.69 | 0.24 |
| zipf | 1000000 | rayon-1 | 20.088 | 0.723 | 0.73 | 1.00 |  |
| zipf | 1000000 | rayon-2 | 16.046 | 3.012 | 0.91 | 1.25 |  |
| zipf | 1000000 | rayon-4 | 6.748 | 1.815 | 2.16 | 2.98 |  |
| zipf | 1000000 | rayon-8 | 5.645 | 1.327 | 2.58 | 3.56 |  |
| zipf | 1000000 | rayon-12 | 5.180 | 0.915 | 2.81 | 3.88 |  |
| zipf | 1000000 | samplesort-1 | 21.485 | 3.199 | 0.68 | 1.00 | 0.93 |
| zipf | 1000000 | samplesort-2 | 13.701 | 2.798 | 1.06 | 1.57 | 1.17 |
| zipf | 1000000 | samplesort-4 | 8.806 | 0.941 | 1.66 | 2.44 | 0.77 |
| zipf | 1000000 | samplesort-8 | 7.473 | 0.978 | 1.95 | 2.87 | 0.76 |
| zipf | 1000000 | samplesort-12 | 6.704 | 1.128 | 2.17 | 3.20 | 0.77 |
| multimodal | 1000000 | std | 15.903 | 3.934 | 1.00 |  |  |
| multimodal | 1000000 | sequential | 104.126 | 10.037 | 0.15 |  |  |
| multimodal | 1000000 | parallel-1 | 106.921 | 4.932 | 0.15 | 1.00 | 0.18 |
| multimodal | 1000000 | parallel-2 | 55.960 | 1.838 | 0.28 | 1.91 | 0.19 |
| multimodal | 1000000 | parallel-4 | 33.137 | 3.350 | 0.48 | 3.23 | 0.22 |
| multimodal | 1000000 | parallel-8 | 22.844 | 0.703 | 0.70 | 4.68 | 0.24 |
| multimodal | 1000000 | parallel-12 | 22.420 | 2.843 | 0.71 | 4.77 | 0.24 |
| multimodal | 1000000 | rayon-1 | 18.846 | 2.863 | 0.84 | 1.00 |  |
| multimodal | 1000000 | rayon-2 | 10.645 | 2.095 | 1.49 | 1.77 |  |
| multimodal | 1000000 | rayon-4 | 7.417 | 1.538 | 2.14 | 2.54 |  |
| multimodal | 1000000 | rayon-8 | 5.434 | 2.031 | 2.93 | 3.47 |  |
| multimodal | 1000000 | rayon-12 | 5.398 | 0.906 | 2.95 | 3.49 |  |
| multimodal | 1000000 | samplesort-1 | 22.841 | 5.719 | 0.70 | 1.00 | 0.83 |
| multimodal | 1000000 | samplesort-2 | 11.889 | 3.377 | 1.34 | 1.92 | 0.90 |
| multimodal | 1000000 | samplesort-4 | 9.376 | 1.684 | 1.70 | 2.44 | 0.79 |
| multimodal | 1000000 | samplesort-8 | 6.909 | 0.424 | 2.30 | 3.31 | 0.79 |
| multimodal | 1000000 | samplesort-12 | 7.425 | 1.723 | 2.14 | 3.08 | 0.73 |
| duplicates | 1000000 | std | 3.104 | 1.705 | 1.00 |  |  |
| duplicates | 1000000 | sequential | 66.047 | 4.463 | 0.05 |  |  |
| duplicates | 1000000 | parallel-1 | 70.791 | 4.072 | 0.04 | 1.00 | 0.08 |
| duplicates | 1000000 | parallel-2 | 38.042 | 1.234 | 0.08 | 1.86 | 0.14 |
| duplicates | 1000000 | parallel-4 | 23.766 | 3.041 | 0.13 | 2.98 | 0.22 |
| duplicates | 1000000 | parallel-8 | 17.265 | 1.654 | 0.18 | 4.10 | 0.30 |
| duplicates | 1000000 | parallel-12 | 16.658 | 2.829 | 0.19 | 4.25 | 0.32 |
| duplicates | 1000000 | rayon-1 | 5.712 | 0.596 | 0.54 | 1.00 |  |
| duplicates | 1000000 | rayon-2 | 5.391 | 0.359 | 0.58 | 1.06 |  |
| duplicates | 1000000 | rayon-4 | 5.320 | 0.333 | 0.58 | 1.07 |  |
| duplicates | 1000000 | rayon-8 | 5.150 | 2.025 | 0.60 | 1.11 |  |
| duplicates | 1000000 | rayon-12 | 5.331 | 0.285 | 0.58 | 1.07 |  |
| duplicates | 1000000 | samplesort-1 | 13.753 | 3.373 | 0.23 | 1.00 | 0.42 |
| duplicates | 1000000 | samplesort-2 | 9.284 | 2.268 | 0.33 | 1.48 | 0.58 |
| duplicates | 1000000 | samplesort-4 | 6.531 | 1.104 | 0.48 | 2.11 | 0.81 |
| duplicates | 1000000 | samplesort-8 | 6.011 | 0.773 | 0.52 | 2.29 | 0.86 |
| duplicates | 1000000 | samplesort-12 | 5.875 | 1.969 | 0.53 | 2.34 | 0.91 |
| constant | 1000000 | std | 0.708 | 0.085 | 1.00 |  |  |
| constant | 1000000 | sequential | 1.316 | 0.161 | 0.54 |  |  |
| constant | 1000000 | parallel-1 | 1.636 | 0.043 | 0.43 | 1.00 | 0.57 |
| constant | 1000000 | parallel-2 | 0.937 | 0.054 | 0.76 | 1.75 | 1.02 |
| constant | 1000000 | parallel-4 | 0.860 | 0.258 | 0.82 | 1.90 | 1.09 |
| constant | 1000000 | parallel-8 | 0.651 | 0.063 | 1.09 | 2.51 | 1.45 |
| constant | 1000000 | parallel-12 | 0.664 | 0.052 | 1.07 | 2.46 | 1.48 |
| constant | 1000000 | rayon-1 | 0.940 | 0.085 | 0.75 | 1.00 |  |
| constant | 1000000 | rayon-2 | 0.958 | 0.113 | 0.74 | 0.98 |  |
| constant | 1000000 | rayon-4 | 0.938 | 0.357 | 0.75 | 1.00 |  |
| constant | 1000000 | rayon-8 | 0.941 | 0.066 | 0.75 | 1.00 |  |
| constant | 1000000 | rayon-12 | 0.983 | 0.457 | 0.72 | 0.96 |  |
| constant | 1000000 | samplesort-1 | 1.631 | 0.070 | 0.43 | 1.00 | 0.58 |
| constant | 1000000 | samplesort-2 | 0.910 | 0.150 | 0.78 | 1.79 | 1.05 |
| constant | 1000000 | samplesort-4 | 0.671 | 0.153 | 1.05 | 2.43 | 1.40 |
| constant | 1000000 | samplesort-8 | 0.620 | 0.026 | 1.14 | 2.63 | 1.52 |
| constant | 1000000 | samplesort-12 | 0.663 | 0.046 | 1.07 | 2.46 | 1.48 |
| clusters | 1000000 | all | DISTURBED | | | | |
| sorted | 1000000 | all | DISTURBED | | | | |
| reverse | 1000000 | std | 1.625 | 1.176 | 1.00 |  |  |
| reverse | 1000000 | sequential | 2.969 | 0.685 | 0.55 |  |  |
| reverse | 1000000 | parallel-1 | 3.172 | 0.511 | 0.51 | 1.00 | 0.70 |
| reverse | 1000000 | parallel-2 | 2.194 | 0.292 | 0.74 | 1.45 | 1.00 |
| reverse | 1000000 | parallel-4 | 2.067 | 0.859 | 0.79 | 1.53 | 1.22 |
| reverse | 1000000 | parallel-8 | 1.967 | 0.733 | 0.83 | 1.61 | 1.01 |
| reverse | 1000000 | parallel-12 | 1.762 | 0.361 | 0.92 | 1.80 | 1.68 |
| reverse | 1000000 | rayon-1 | 2.218 | 0.675 | 0.73 | 1.00 |  |
| reverse | 1000000 | rayon-2 | 2.194 | 1.325 | 0.74 | 1.01 |  |
| reverse | 1000000 | rayon-4 | 2.530 | 1.062 | 0.64 | 0.88 |  |
| reverse | 1000000 | rayon-8 | 1.993 | 1.191 | 0.82 | 1.11 |  |
| reverse | 1000000 | rayon-12 | 2.953 | 1.517 | 0.55 | 0.75 |  |
| reverse | 1000000 | samplesort-1 | 3.278 | 0.373 | 0.50 | 1.00 | 0.68 |
| reverse | 1000000 | samplesort-2 | 3.067 | 0.366 | 0.53 | 1.07 | 0.72 |
| reverse | 1000000 | samplesort-4 | 1.826 | 0.658 | 0.89 | 1.80 | 1.39 |
| reverse | 1000000 | samplesort-8 | 1.881 | 0.547 | 0.86 | 1.74 | 1.06 |
| reverse | 1000000 | samplesort-12 | 1.938 | 0.534 | 0.84 | 1.69 | 1.52 |
| uniform | 10000000 | std | 247.838 | 11.611 | 1.00 |  |  |
| uniform | 10000000 | sequential | 650.185 | 19.748 | 0.38 |  |  |
| uniform | 10000000 | parallel-1 | 638.993 | 24.744 | 0.39 | 1.00 | 0.57 |
| uniform | 10000000 | parallel-2 | 363.644 | 16.412 | 0.68 | 1.76 | 0.55 |
| uniform | 10000000 | parallel-4 | 202.194 | 8.795 | 1.23 | 3.16 | 0.65 |
| uniform | 10000000 | parallel-8 | 153.190 | 8.217 | 1.62 | 4.17 | 0.72 |
| uniform | 10000000 | parallel-12 | 150.329 | 6.670 | 1.65 | 4.25 | 0.70 |
| uniform | 10000000 | rayon-1 | 365.042 | 28.919 | 0.68 | 1.00 |  |
| uniform | 10000000 | rayon-2 | 201.645 | 10.505 | 1.23 | 1.81 |  |
| uniform | 10000000 | rayon-4 | 131.722 | 10.939 | 1.88 | 2.77 |  |
| uniform | 10000000 | rayon-8 | 110.231 | 8.167 | 2.25 | 3.31 |  |
| uniform | 10000000 | rayon-12 | 105.657 | 11.872 | 2.35 | 3.45 |  |
| uniform | 10000000 | samplesort-1 | 308.459 | 7.730 | 0.80 | 1.00 | 1.18 |
| uniform | 10000000 | samplesort-2 | 192.598 | 6.413 | 1.29 | 1.60 | 1.05 |
| uniform | 10000000 | samplesort-4 | 125.367 | 7.253 | 1.98 | 2.46 | 1.05 |
| uniform | 10000000 | samplesort-8 | 108.338 | 3.965 | 2.29 | 2.85 | 1.02 |
| uniform | 10000000 | samplesort-12 | 105.485 | 5.386 | 2.35 | 2.92 | 1.00 |
| log-uniform | 10000000 | std | 278.385 | 31.972 | 1.00 |  |  |
| log-uniform | 10000000 | sequential | 645.543 | 30.643 | 0.43 |  |  |
| log-uniform | 10000000 | parallel-1 | 652.679 | 15.630 | 0.43 | 1.00 | 0.57 |
| log-uniform | 10000000 | parallel-2 | 353.684 | 22.899 | 0.79 | 1.85 | 0.62 |
| log-uniform | 10000000 | parallel-4 | 224.510 | 18.611 | 1.24 | 2.91 | 0.63 |
| log-uniform | 10000000 | parallel-8 | 171.341 | 10.932 | 1.62 | 3.81 | 0.70 |
| log-uniform | 10000000 | parallel-12 | 155.622 | 7.647 | 1.79 | 4.19 | 0.69 |
| log-uniform | 10000000 | rayon-1 | 373.595 | 19.800 | 0.75 | 1.00 |  |
| log-uniform | 10000000 | rayon-2 | 218.368 | 14.602 | 1.27 | 1.71 |  |
| log-uniform | 10000000 | rayon-4 | 141.586 | 12.292 | 1.97 | 2.64 |  |
| log-uniform | 10000000 | rayon-8 | 119.109 | 14.091 | 2.34 | 3.14 |  |
| log-uniform | 10000000 | rayon-12 | 107.280 | 15.870 | 2.59 | 3.48 |  |
| log-uniform | 10000000 | samplesort-1 | 318.222 | 25.086 | 0.87 | 1.00 | 1.17 |
| log-uniform | 10000000 | samplesort-2 | 192.775 | 11.603 | 1.44 | 1.65 | 1.13 |
| log-uniform | 10000000 | samplesort-4 | 136.578 | 22.022 | 2.04 | 2.33 | 1.04 |
| log-uniform | 10000000 | samplesort-8 | 119.175 | 3.608 | 2.34 | 2.67 | 1.00 |
| log-uniform | 10000000 | samplesort-12 | 111.928 | 10.376 | 2.49 | 2.84 | 0.96 |
| normal | 10000000 | std | 272.735 | 33.691 | 1.00 |  |  |
| normal | 10000000 | sequential | 665.157 | 72.925 | 0.41 |  |  |
| normal | 10000000 | parallel-1 | 640.011 | 28.166 | 0.43 | 1.00 | 0.58 |
| normal | 10000000 | parallel-2 | 362.054 | 52.038 | 0.75 | 1.77 | 0.57 |
| normal | 10000000 | parallel-4 | 201.203 | 16.285 | 1.36 | 3.18 | 0.67 |
| normal | 10000000 | parallel-8 | 158.308 | 13.432 | 1.72 | 4.04 | 0.71 |
| normal | 10000000 | parallel-12 | 151.614 | 17.566 | 1.80 | 4.22 | 0.71 |
| normal | 10000000 | rayon-1 | 369.912 | 18.876 | 0.74 | 1.00 |  |
| normal | 10000000 | rayon-2 | 205.345 | 5.912 | 1.33 | 1.80 |  |
| normal | 10000000 | rayon-4 | 134.459 | 14.372 | 2.03 | 2.75 |  |
| normal | 10000000 | rayon-8 | 112.831 | 14.347 | 2.42 | 3.28 |  |
| normal | 10000000 | rayon-12 | 107.473 | 12.303 | 2.54 | 3.44 |  |
| normal | 10000000 | samplesort-1 | 328.839 | 38.954 | 0.83 | 1.00 | 1.12 |
| normal | 10000000 | samplesort-2 | 189.822 | 17.653 | 1.44 | 1.73 | 1.08 |
| normal | 10000000 | samplesort-4 | 132.077 | 7.781 | 2.06 | 2.49 | 1.02 |
| normal | 10000000 | samplesort-8 | 110.279 | 10.348 | 2.47 | 2.98 | 1.02 |
| normal | 10000000 | samplesort-12 | 112.816 | 5.098 | 2.42 | 2.91 | 0.95 |
| lognormal | 10000000 | std | 245.162 | 51.686 | 1.00 |  |  |
| lognormal | 10000000 | sequential | 671.984 | 83.776 | 0.36 |  |  |
| lognormal | 10000000 | parallel-1 | 741.815 | 96.746 | 0.33 | 1.00 | 0.37 |
| lognormal | 10000000 | parallel-2 | 379.549 | 59.113 | 0.65 | 1.95 | 0.46 |
| lognormal | 10000000 | parallel-4 | 231.419 | 30.151 | 1.06 | 3.21 | 0.54 |
| lognormal | 10000000 | parallel-8 | 177.006 | 27.918 | 1.39 | 4.19 | 0.70 |
| lognormal | 10000000 | parallel-12 | 169.476 | 24.812 | 1.45 | 4.38 | 0.76 |
| lognormal | 10000000 | rayon-1 | 274.681 | 112.456 | 0.89 | 1.00 |  |
| lognormal | 10000000 | rayon-2 | 173.425 | 38.632 | 1.41 | 1.58 |  |
| lognormal | 10000000 | rayon-4 | 125.632 | 13.590 | 1.95 | 2.19 |  |
| lognormal | 10000000 | rayon-8 | 124.130 | 12.876 | 1.98 | 2.21 |  |
| lognormal | 10000000 | rayon-12 | 128.970 | 17.411 | 1.90 | 2.13 |  |
| lognormal | 10000000 | samplesort-1 | 280.258 | 32.459 | 0.87 | 1.00 | 0.98 |
| lognormal | 10000000 | samplesort-2 | 188.955 | 18.688 | 1.30 | 1.48 | 0.92 |
| lognormal | 10000000 | samplesort-4 | 141.327 | 12.559 | 1.73 | 1.98 | 0.89 |
| lognormal | 10000000 | samplesort-8 | 122.679 | 11.484 | 2.00 | 2.28 | 1.01 |
| lognormal | 10000000 | samplesort-12 | 119.028 | 8.383 | 2.06 | 2.35 | 1.08 |
| exponential | 10000000 | std | 290.908 | 37.833 | 1.00 |  |  |
| exponential | 10000000 | sequential | 952.208 | 63.592 | 0.31 |  |  |
| exponential | 10000000 | parallel-1 | 963.640 | 83.615 | 0.30 | 1.00 | 0.39 |
| exponential | 10000000 | parallel-2 | 530.901 | 22.181 | 0.55 | 1.82 | 0.41 |
| exponential | 10000000 | parallel-4 | 320.041 | 21.041 | 0.91 | 3.01 | 0.47 |
| exponential | 10000000 | parallel-8 | 248.381 | 17.769 | 1.17 | 3.88 | 0.52 |
| exponential | 10000000 | parallel-12 | 239.573 | 21.604 | 1.21 | 4.02 | 0.52 |
| exponential | 10000000 | rayon-1 | 377.808 | 27.149 | 0.77 | 1.00 |  |
| exponential | 10000000 | rayon-2 | 217.120 | 30.923 | 1.34 | 1.74 |  |
| exponential | 10000000 | rayon-4 | 150.012 | 19.807 | 1.94 | 2.52 |  |
| exponential | 10000000 | rayon-8 | 128.671 | 13.001 | 2.26 | 2.94 |  |
| exponential | 10000000 | rayon-12 | 124.228 | 23.138 | 2.34 | 3.04 |  |
| exponential | 10000000 | samplesort-1 | 338.922 | 41.741 | 0.86 | 1.00 | 1.11 |
| exponential | 10000000 | samplesort-2 | 205.325 | 31.880 | 1.42 | 1.65 | 1.06 |
| exponential | 10000000 | samplesort-4 | 145.312 | 22.817 | 2.00 | 2.33 | 1.03 |
| exponential | 10000000 | samplesort-8 | 122.115 | 17.574 | 2.38 | 2.78 | 1.05 |
| exponential | 10000000 | samplesort-12 | 126.857 | 17.123 | 2.29 | 2.67 | 0.98 |
| pareto | 10000000 | std | 65.006 | 7.882 | 1.00 |  |  |
| pareto | 10000000 | sequential | 546.733 | 28.072 | 0.12 |  |  |
| pareto | 10000000 | parallel-1 | 560.469 | 29.833 | 0.12 | 1.00 | 0.13 |
| pareto | 10000000 | parallel-2 | 312.287 | 9.559 | 0.21 | 1.79 | 0.17 |
| pareto | 10000000 | parallel-4 | 176.731 | 12.940 | 0.37 | 3.17 | 0.32 |
| pareto | 10000000 | parallel-8 | 139.576 | 6.362 | 0.47 | 4.02 | 0.38 |
| pareto | 10000000 | parallel-12 | 136.253 | 13.852 | 0.48 | 4.11 | 0.41 |
| pareto | 10000000 | rayon-1 | 70.860 | 8.739 | 0.92 | 1.00 |  |
| pareto | 10000000 | rayon-2 | 52.635 | 7.593 | 1.24 | 1.35 |  |
| pareto | 10000000 | rayon-4 | 56.596 | 4.483 | 1.15 | 1.25 |  |
| pareto | 10000000 | rayon-8 | 53.172 | 4.856 | 1.22 | 1.33 |  |
| pareto | 10000000 | rayon-12 | 55.606 | 8.256 | 1.17 | 1.27 |  |
| pareto | 10000000 | samplesort-1 | 162.925 | 8.020 | 0.40 | 1.00 | 0.43 |
| pareto | 10000000 | samplesort-2 | 119.593 | 9.351 | 0.54 | 1.36 | 0.44 |
| pareto | 10000000 | samplesort-4 | 97.702 | 14.345 | 0.67 | 1.67 | 0.58 |
| pareto | 10000000 | samplesort-8 | 91.576 | 5.657 | 0.71 | 1.78 | 0.58 |
| pareto | 10000000 | samplesort-12 | 88.278 | 3.044 | 0.74 | 1.85 | 0.63 |
| zipf | 10000000 | std | 169.571 | 17.400 | 1.00 |  |  |
| zipf | 10000000 | sequential | 963.663 | 29.474 | 0.18 |  |  |
| zipf | 10000000 | parallel-1 | 948.768 | 20.840 | 0.18 | 1.00 | 0.22 |
| zipf | 10000000 | parallel-2 | 537.336 | 24.137 | 0.32 | 1.77 | 0.25 |
| zipf | 10000000 | parallel-4 | 307.925 | 29.945 | 0.55 | 3.08 | 0.31 |
| zipf | 10000000 | parallel-8 | 246.250 | 30.687 | 0.69 | 3.85 | 0.39 |
| zipf | 10000000 | parallel-12 | 213.428 | 20.736 | 0.79 | 4.45 | 0.47 |
| zipf | 10000000 | rayon-1 | 208.353 | 28.695 | 0.81 | 1.00 |  |
| zipf | 10000000 | rayon-2 | 132.296 | 11.089 | 1.28 | 1.57 |  |
| zipf | 10000000 | rayon-4 | 96.966 | 18.638 | 1.75 | 2.15 |  |
| zipf | 10000000 | rayon-8 | 96.725 | 13.194 | 1.75 | 2.15 |  |
| zipf | 10000000 | rayon-12 | 100.901 | 11.734 | 1.68 | 2.06 |  |
| zipf | 10000000 | samplesort-1 | 233.159 | 14.698 | 0.73 | 1.00 | 0.89 |
| zipf | 10000000 | samplesort-2 | 147.690 | 17.594 | 1.15 | 1.58 | 0.90 |
| zipf | 10000000 | samplesort-4 | 116.136 | 12.771 | 1.46 | 2.01 | 0.83 |
| zipf | 10000000 | samplesort-8 | 108.150 | 11.570 | 1.57 | 2.16 | 0.89 |
| zipf | 10000000 | samplesort-12 | 101.643 | 9.169 | 1.67 | 2.29 | 0.99 |
| multimodal | 10000000 | std | 192.930 | 9.852 | 1.00 |  |  |
| multimodal | 10000000 | sequential | 1076.546 | 56.142 | 0.18 |  |  |
| multimodal | 10000000 | parallel-1 | 1078.136 | 35.865 | 0.18 | 1.00 | 0.20 |
| multimodal | 10000000 | parallel-2 | 597.754 | 18.463 | 0.32 | 1.80 | 0.24 |
| multimodal | 10000000 | parallel-4 | 355.687 | 22.112 | 0.54 | 3.03 | 0.31 |
| multimodal | 10000000 | parallel-8 | 257.988 | 23.031 | 0.75 | 4.18 | 0.41 |
| multimodal | 10000000 | parallel-12 | 240.976 | 23.491 | 0.80 | 4.47 | 0.45 |
| multimodal | 10000000 | rayon-1 | 220.450 | 17.312 | 0.88 | 1.00 |  |
| multimodal | 10000000 | rayon-2 | 144.438 | 18.111 | 1.34 | 1.53 |  |
| multimodal | 10000000 | rayon-4 | 108.973 | 22.476 | 1.77 | 2.02 |  |
| multimodal | 10000000 | rayon-8 | 106.049 | 20.684 | 1.82 | 2.08 |  |
| multimodal | 10000000 | rayon-12 | 107.958 | 11.729 | 1.79 | 2.04 |  |
| multimodal | 10000000 | samplesort-1 | 257.069 | 14.093 | 0.75 | 1.00 | 0.86 |
| multimodal | 10000000 | samplesort-2 | 160.872 | 17.190 | 1.20 | 1.60 | 0.90 |
| multimodal | 10000000 | samplesort-4 | 117.783 | 12.098 | 1.64 | 2.18 | 0.93 |
| multimodal | 10000000 | samplesort-8 | 110.378 | 11.669 | 1.75 | 2.33 | 0.96 |
| multimodal | 10000000 | samplesort-12 | 106.899 | 9.420 | 1.80 | 2.40 | 1.01 |
| duplicates | 10000000 | std | 39.886 | 11.993 | 1.00 |  |  |
| duplicates | 10000000 | sequential | 683.416 | 33.053 | 0.06 |  |  |
| duplicates | 10000000 | parallel-1 | 709.506 | 22.882 | 0.06 | 1.00 | 0.05 |
| duplicates | 10000000 | parallel-2 | 391.020 | 20.165 | 0.10 | 1.81 | 0.08 |
| duplicates | 10000000 | parallel-4 | 244.436 | 11.926 | 0.16 | 2.90 | 0.12 |
| duplicates | 10000000 | parallel-8 | 173.665 | 17.104 | 0.23 | 4.09 | 0.18 |
| duplicates | 10000000 | parallel-12 | 148.334 | 11.151 | 0.27 | 4.78 | 0.19 |
| duplicates | 10000000 | rayon-1 | 34.830 | 7.266 | 1.15 | 1.00 |  |
| duplicates | 10000000 | rayon-2 | 31.792 | 5.928 | 1.25 | 1.10 |  |
| duplicates | 10000000 | rayon-4 | 29.215 | 2.128 | 1.37 | 1.19 |  |
| duplicates | 10000000 | rayon-8 | 31.763 | 7.812 | 1.26 | 1.10 |  |
| duplicates | 10000000 | rayon-12 | 28.853 | 3.169 | 1.38 | 1.21 |  |
| duplicates | 10000000 | samplesort-1 | 173.296 | 17.344 | 0.23 | 1.00 | 0.20 |
| duplicates | 10000000 | samplesort-2 | 118.219 | 8.402 | 0.34 | 1.47 | 0.27 |
| duplicates | 10000000 | samplesort-4 | 96.585 | 4.300 | 0.41 | 1.79 | 0.30 |
| duplicates | 10000000 | samplesort-8 | 96.167 | 10.943 | 0.41 | 1.80 | 0.33 |
| duplicates | 10000000 | samplesort-12 | 93.114 | 15.199 | 0.43 | 1.86 | 0.31 |
| constant | 10000000 | std | 6.969 | 0.979 | 1.00 |  |  |
| constant | 10000000 | sequential | 13.687 | 1.404 | 0.51 |  |  |
| constant | 10000000 | parallel-1 | 16.476 | 1.279 | 0.42 | 1.00 | 0.54 |
| constant | 10000000 | parallel-2 | 8.697 | 0.439 | 0.80 | 1.89 | 1.02 |
| constant | 10000000 | parallel-4 | 5.123 | 0.602 | 1.36 | 3.22 | 1.79 |
| constant | 10000000 | parallel-8 | 4.868 | 0.432 | 1.43 | 3.38 | 1.85 |
| constant | 10000000 | parallel-12 | 4.854 | 0.434 | 1.44 | 3.39 | 1.79 |
| constant | 10000000 | rayon-1 | 8.841 | 2.284 | 0.79 | 1.00 |  |
| constant | 10000000 | rayon-2 | 8.845 | 1.415 | 0.79 | 1.00 |  |
| constant | 10000000 | rayon-4 | 9.180 | 0.544 | 0.76 | 0.96 |  |
| constant | 10000000 | rayon-8 | 9.019 | 0.283 | 0.77 | 0.98 |  |
| constant | 10000000 | rayon-12 | 8.697 | 0.470 | 0.80 | 1.02 |  |
| constant | 10000000 | samplesort-1 | 17.009 | 1.538 | 0.41 | 1.00 | 0.52 |
| constant | 10000000 | samplesort-2 | 8.703 | 0.820 | 0.80 | 1.95 | 1.02 |
| constant | 10000000 | samplesort-4 | 5.031 | 0.438 | 1.39 | 3.38 | 1.82 |
| constant | 10000000 | samplesort-8 | 4.800 | 0.292 | 1.45 | 3.54 | 1.88 |
| constant | 10000000 | samplesort-12 | 4.997 | 0.306 | 1.39 | 3.40 | 1.74 |
| clusters | 10000000 | std | 109.176 | 4.354 | 1.00 |  |  |
| clusters | 10000000 | sequential | 862.496 | 26.023 | 0.13 |  |  |
| clusters | 10000000 | parallel-1 | 860.742 | 20.439 | 0.13 | 1.00 | 0.17 |
| clusters | 10000000 | parallel-2 | 453.748 | 14.251 | 0.24 | 1.90 | 0.20 |
| clusters | 10000000 | parallel-4 | 262.291 | 8.832 | 0.42 | 3.28 | 0.25 |
| clusters | 10000000 | parallel-8 | 179.769 | 11.941 | 0.61 | 4.79 | 0.33 |
| clusters | 10000000 | parallel-12 | 173.475 | 13.211 | 0.63 | 4.96 | 0.28 |
| clusters | 10000000 | rayon-1 | 143.716 | 3.233 | 0.76 | 1.00 |  |
| clusters | 10000000 | rayon-2 | 90.775 | 3.405 | 1.20 | 1.58 |  |
| clusters | 10000000 | rayon-4 | 66.661 | 22.141 | 1.64 | 2.16 |  |
| clusters | 10000000 | rayon-8 | 60.034 | 11.981 | 1.82 | 2.39 |  |
| clusters | 10000000 | rayon-12 | 49.292 | 8.243 | 2.21 | 2.92 |  |
| clusters | 10000000 | samplesort-1 | 220.774 | 14.017 | 0.49 | 1.00 | 0.65 |
| clusters | 10000000 | samplesort-2 | 137.207 | 5.861 | 0.80 | 1.61 | 0.66 |
| clusters | 10000000 | samplesort-4 | 103.291 | 11.959 | 1.06 | 2.14 | 0.65 |
| clusters | 10000000 | samplesort-8 | 93.796 | 4.592 | 1.16 | 2.35 | 0.64 |
| clusters | 10000000 | samplesort-12 | 93.325 | 4.402 | 1.17 | 2.37 | 0.53 |
| sorted | 10000000 | std | 7.637 | 2.225 | 1.00 |  |  |
| sorted | 10000000 | sequential | 16.473 | 1.958 | 0.46 |  |  |
| sorted | 10000000 | parallel-1 | 21.717 | 2.477 | 0.35 | 1.00 | 0.43 |
| sorted | 10000000 | parallel-2 | 12.509 | 3.506 | 0.61 | 1.74 | 0.72 |
| sorted | 10000000 | parallel-4 | 5.828 | 1.288 | 1.31 | 3.73 | 1.65 |
| sorted | 10000000 | parallel-8 | 5.363 | 0.908 | 1.42 | 4.05 | 1.66 |
| sorted | 10000000 | parallel-12 | 4.952 | 1.289 | 1.54 | 4.39 | 1.77 |
| sorted | 10000000 | rayon-1 | 9.275 | 1.367 | 0.82 | 1.00 |  |
| sorted | 10000000 | rayon-2 | 8.965 | 1.862 | 0.85 | 1.03 |  |
| sorted | 10000000 | rayon-4 | 9.605 | 2.154 | 0.80 | 0.97 |  |
| sorted | 10000000 | rayon-8 | 8.921 | 1.678 | 0.86 | 1.04 |  |
| sorted | 10000000 | rayon-12 | 8.787 | 1.157 | 0.87 | 1.06 |  |
| sorted | 10000000 | samplesort-1 | 19.865 | 1.785 | 0.38 | 1.00 | 0.47 |
| sorted | 10000000 | samplesort-2 | 11.266 | 1.401 | 0.68 | 1.76 | 0.80 |
| sorted | 10000000 | samplesort-4 | 7.133 | 1.540 | 1.07 | 2.78 | 1.35 |
| sorted | 10000000 | samplesort-8 | 5.127 | 1.043 | 1.49 | 3.87 | 1.74 |
| sorted | 10000000 | samplesort-12 | 5.100 | 1.386 | 1.50 | 3.90 | 1.72 |
| reverse | 10000000 | std | 19.833 | 2.611 | 1.00 |  |  |
| reverse | 10000000 | sequential | 28.061 | 3.410 | 0.71 |  |  |
| reverse | 10000000 | parallel-1 | 33.281 | 7.000 | 0.60 | 1.00 | 0.66 |
| reverse | 10000000 | parallel-2 | 23.165 | 3.103 | 0.86 | 1.44 | 0.94 |
| reverse | 10000000 | parallel-4 | 18.376 | 3.981 | 1.08 | 1.81 | 1.11 |
| reverse | 10000000 | parallel-8 | 18.691 | 7.184 | 1.06 | 1.78 | 1.10 |
| reverse | 10000000 | parallel-12 | 16.486 | 3.132 | 1.20 | 2.02 | 1.17 |
| reverse | 10000000 | rayon-1 | 21.812 | 4.964 | 0.91 | 1.00 |  |
| reverse | 10000000 | rayon-2 | 21.694 | 3.872 | 0.91 | 1.01 |  |
| reverse | 10000000 | rayon-4 | 20.316 | 3.719 | 0.98 | 1.07 |  |
| reverse | 10000000 | rayon-8 | 20.589 | 4.648 | 0.96 | 1.06 |  |
| reverse | 10000000 | rayon-12 | 19.339 | 2.255 | 1.03 | 1.13 |  |
| reverse | 10000000 | samplesort-1 | 34.612 | 3.447 | 0.57 | 1.00 | 0.63 |
| reverse | 10000000 | samplesort-2 | 23.875 | 3.836 | 0.83 | 1.45 | 0.91 |
| reverse | 10000000 | samplesort-4 | 16.963 | 5.021 | 1.17 | 2.04 | 1.20 |
| reverse | 10000000 | samplesort-8 | 16.829 | 5.219 | 1.18 | 2.06 | 1.22 |
| reverse | 10000000 | samplesort-12 | 17.619 | 4.638 | 1.13 | 1.96 | 1.10 |
