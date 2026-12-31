| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over 1 worker |
|---|---:|---|---:|---:|---:|---:|
| uniform | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| uniform | 1000 | sequential | 0.009 | 0.000 | 1.00 |  |
| uniform | 1000 | parallel-1 | 0.009 | 0.000 | 1.01 | 1.00 |
| uniform | 1000 | parallel-2 | 0.009 | 0.000 | 1.01 | 1.00 |
| uniform | 1000 | parallel-4 | 0.009 | 0.000 | 1.00 | 1.00 |
| uniform | 1000 | parallel-8 | 0.009 | 0.000 | 1.00 | 1.00 |
| uniform | 1000 | parallel-12 | 0.009 | 0.000 | 1.00 | 0.99 |
| log-uniform | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| log-uniform | 1000 | sequential | 0.009 | 0.000 | 1.00 |  |
| log-uniform | 1000 | parallel-1 | 0.009 | 0.000 | 1.00 | 1.00 |
| log-uniform | 1000 | parallel-2 | 0.009 | 0.000 | 1.01 | 1.00 |
| log-uniform | 1000 | parallel-4 | 0.009 | 0.000 | 1.01 | 1.00 |
| log-uniform | 1000 | parallel-8 | 0.009 | 0.000 | 1.01 | 1.00 |
| log-uniform | 1000 | parallel-12 | 0.009 | 0.000 | 1.01 | 1.00 |
| normal | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| normal | 1000 | sequential | 0.009 | 0.000 | 1.01 |  |
| normal | 1000 | parallel-1 | 0.009 | 0.000 | 1.00 | 1.00 |
| normal | 1000 | parallel-2 | 0.009 | 0.000 | 1.01 | 1.00 |
| normal | 1000 | parallel-4 | 0.009 | 0.000 | 1.01 | 1.00 |
| normal | 1000 | parallel-8 | 0.009 | 0.000 | 1.00 | 1.00 |
| normal | 1000 | parallel-12 | 0.009 | 0.000 | 1.00 | 1.00 |
| lognormal | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| lognormal | 1000 | sequential | 0.009 | 0.000 | 0.99 |  |
| lognormal | 1000 | parallel-1 | 0.009 | 0.000 | 1.00 | 1.00 |
| lognormal | 1000 | parallel-2 | 0.009 | 0.000 | 1.00 | 1.00 |
| lognormal | 1000 | parallel-4 | 0.009 | 0.000 | 1.00 | 1.00 |
| lognormal | 1000 | parallel-8 | 0.009 | 0.000 | 1.00 | 1.00 |
| lognormal | 1000 | parallel-12 | 0.009 | 0.000 | 1.00 | 1.00 |
| exponential | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| exponential | 1000 | sequential | 0.009 | 0.000 | 1.00 |  |
| exponential | 1000 | parallel-1 | 0.009 | 0.000 | 1.00 | 1.00 |
| exponential | 1000 | parallel-2 | 0.009 | 0.000 | 1.00 | 1.00 |
| exponential | 1000 | parallel-4 | 0.009 | 0.000 | 1.00 | 1.00 |
| exponential | 1000 | parallel-8 | 0.009 | 0.000 | 1.00 | 1.00 |
| exponential | 1000 | parallel-12 | 0.009 | 0.000 | 1.00 | 1.00 |
| pareto | 1000 | std | 0.005 | 0.000 | 1.00 |  |
| pareto | 1000 | sequential | 0.005 | 0.000 | 0.99 |  |
| pareto | 1000 | parallel-1 | 0.005 | 0.000 | 0.99 | 1.00 |
| pareto | 1000 | parallel-2 | 0.005 | 0.000 | 1.00 | 1.01 |
| pareto | 1000 | parallel-4 | 0.005 | 0.000 | 1.00 | 1.00 |
| pareto | 1000 | parallel-8 | 0.005 | 0.000 | 1.00 | 1.01 |
| pareto | 1000 | parallel-12 | 0.005 | 0.000 | 1.00 | 1.01 |
| zipf | 1000 | std | 0.008 | 0.000 | 1.00 |  |
| zipf | 1000 | sequential | 0.009 | 0.000 | 0.99 |  |
| zipf | 1000 | parallel-1 | 0.008 | 0.000 | 1.00 | 1.00 |
| zipf | 1000 | parallel-2 | 0.009 | 0.000 | 1.00 | 1.00 |
| zipf | 1000 | parallel-4 | 0.008 | 0.000 | 1.00 | 1.00 |
| zipf | 1000 | parallel-8 | 0.009 | 0.000 | 1.00 | 1.00 |
| zipf | 1000 | parallel-12 | 0.009 | 0.000 | 1.00 | 1.00 |
| multimodal | 1000 | std | 0.008 | 0.000 | 1.00 |  |
| multimodal | 1000 | sequential | 0.008 | 0.000 | 1.00 |  |
| multimodal | 1000 | parallel-1 | 0.008 | 0.000 | 1.00 | 1.00 |
| multimodal | 1000 | parallel-2 | 0.008 | 0.000 | 1.00 | 1.00 |
| multimodal | 1000 | parallel-4 | 0.008 | 0.000 | 1.01 | 1.00 |
| multimodal | 1000 | parallel-8 | 0.008 | 0.000 | 1.00 | 1.00 |
| multimodal | 1000 | parallel-12 | 0.008 | 0.000 | 1.00 | 1.00 |
| duplicates | 1000 | std | 0.003 | 0.000 | 1.00 |  |
| duplicates | 1000 | sequential | 0.003 | 0.000 | 0.99 |  |
| duplicates | 1000 | parallel-1 | 0.003 | 0.000 | 1.01 | 1.00 |
| duplicates | 1000 | parallel-2 | 0.003 | 0.000 | 1.01 | 1.00 |
| duplicates | 1000 | parallel-4 | 0.003 | 0.000 | 1.00 | 0.99 |
| duplicates | 1000 | parallel-8 | 0.003 | 0.000 | 1.00 | 0.99 |
| duplicates | 1000 | parallel-12 | 0.003 | 0.000 | 1.00 | 0.99 |
| constant | 1000 | std | 0.000 | 0.000 | 1.00 |  |
| constant | 1000 | sequential | 0.000 | 0.000 | 1.00 |  |
| constant | 1000 | parallel-1 | 0.000 | 0.000 | 1.04 | 1.00 |
| constant | 1000 | parallel-2 | 0.000 | 0.000 | 1.05 | 1.01 |
| constant | 1000 | parallel-4 | 0.000 | 0.000 | 1.05 | 1.01 |
| constant | 1000 | parallel-8 | 0.000 | 0.000 | 1.04 | 1.00 |
| constant | 1000 | parallel-12 | 0.000 | 0.000 | 1.04 | 1.00 |
| clusters | 1000 | std | 0.005 | 0.000 | 1.00 |  |
| clusters | 1000 | sequential | 0.005 | 0.000 | 1.00 |  |
| clusters | 1000 | parallel-1 | 0.005 | 0.000 | 1.00 | 1.00 |
| clusters | 1000 | parallel-2 | 0.005 | 0.000 | 1.00 | 1.00 |
| clusters | 1000 | parallel-4 | 0.005 | 0.000 | 1.01 | 1.01 |
| clusters | 1000 | parallel-8 | 0.005 | 0.000 | 1.00 | 1.00 |
| clusters | 1000 | parallel-12 | 0.005 | 0.000 | 1.00 | 1.00 |
| sorted | 1000 | std | 0.000 | 0.000 | 1.00 |  |
| sorted | 1000 | sequential | 0.000 | 0.000 | 0.99 |  |
| sorted | 1000 | parallel-1 | 0.000 | 0.000 | 1.04 | 1.00 |
| sorted | 1000 | parallel-2 | 0.000 | 0.000 | 1.05 | 1.00 |
| sorted | 1000 | parallel-4 | 0.000 | 0.000 | 1.04 | 1.00 |
| sorted | 1000 | parallel-8 | 0.000 | 0.000 | 1.04 | 0.99 |
| sorted | 1000 | parallel-12 | 0.000 | 0.000 | 1.04 | 1.00 |
| reverse | 1000 | std | 0.001 | 0.000 | 1.00 |  |
| reverse | 1000 | sequential | 0.001 | 0.000 | 0.99 |  |
| reverse | 1000 | parallel-1 | 0.001 | 0.000 | 1.02 | 1.00 |
| reverse | 1000 | parallel-2 | 0.001 | 0.000 | 1.03 | 1.01 |
| reverse | 1000 | parallel-4 | 0.001 | 0.000 | 1.03 | 1.01 |
| reverse | 1000 | parallel-8 | 0.001 | 0.000 | 1.02 | 1.00 |
| reverse | 1000 | parallel-12 | 0.001 | 0.000 | 1.03 | 1.01 |
| uniform | 10000 | std | 0.129 | 0.010 | 1.00 |  |
| uniform | 10000 | sequential | 0.131 | 0.003 | 0.99 |  |
| uniform | 10000 | parallel-1 | 0.130 | 0.004 | 1.00 | 1.00 |
| uniform | 10000 | parallel-2 | 0.131 | 0.004 | 0.99 | 0.99 |
| uniform | 10000 | parallel-4 | 0.128 | 0.004 | 1.01 | 1.01 |
| uniform | 10000 | parallel-8 | 0.129 | 0.004 | 1.00 | 1.00 |
| uniform | 10000 | parallel-12 | 0.128 | 0.004 | 1.01 | 1.01 |
| log-uniform | 10000 | std | 0.125 | 0.004 | 1.00 |  |
| log-uniform | 10000 | sequential | 0.123 | 0.004 | 1.01 |  |
| log-uniform | 10000 | parallel-1 | 0.125 | 0.004 | 1.00 | 1.00 |
| log-uniform | 10000 | parallel-2 | 0.124 | 0.004 | 1.01 | 1.01 |
| log-uniform | 10000 | parallel-4 | 0.126 | 0.005 | 0.99 | 0.99 |
| log-uniform | 10000 | parallel-8 | 0.125 | 0.004 | 1.00 | 1.00 |
| log-uniform | 10000 | parallel-12 | 0.127 | 0.007 | 0.98 | 0.98 |
| normal | 10000 | std | 0.121 | 0.003 | 1.00 |  |
| normal | 10000 | sequential | 0.120 | 0.002 | 1.00 |  |
| normal | 10000 | parallel-1 | 0.120 | 0.003 | 1.00 | 1.00 |
| normal | 10000 | parallel-2 | 0.120 | 0.004 | 1.00 | 1.00 |
| normal | 10000 | parallel-4 | 0.120 | 0.001 | 1.00 | 1.00 |
| normal | 10000 | parallel-8 | 0.121 | 0.003 | 1.00 | 1.00 |
| normal | 10000 | parallel-12 | 0.122 | 0.003 | 0.99 | 0.99 |
| lognormal | 10000 | std | 0.122 | 0.003 | 1.00 |  |
| lognormal | 10000 | sequential | 0.120 | 0.001 | 1.02 |  |
| lognormal | 10000 | parallel-1 | 0.120 | 0.000 | 1.02 | 1.00 |
| lognormal | 10000 | parallel-2 | 0.120 | 0.001 | 1.02 | 1.00 |
| lognormal | 10000 | parallel-4 | 0.120 | 0.001 | 1.02 | 1.00 |
| lognormal | 10000 | parallel-8 | 0.120 | 0.001 | 1.02 | 1.00 |
| lognormal | 10000 | parallel-12 | 0.120 | 0.000 | 1.02 | 1.00 |
| exponential | 10000 | std | 0.117 | 0.001 | 1.00 |  |
| exponential | 10000 | sequential | 0.117 | 0.002 | 1.00 |  |
| exponential | 10000 | parallel-1 | 0.117 | 0.003 | 1.00 | 1.00 |
| exponential | 10000 | parallel-2 | 0.117 | 0.005 | 1.00 | 1.00 |
| exponential | 10000 | parallel-4 | 0.117 | 0.003 | 1.00 | 1.00 |
| exponential | 10000 | parallel-8 | 0.117 | 0.000 | 1.00 | 1.00 |
| exponential | 10000 | parallel-12 | 0.117 | 0.001 | 1.00 | 1.00 |
| pareto | 10000 | std | 0.034 | 0.000 | 1.00 |  |
| pareto | 10000 | sequential | 0.034 | 0.000 | 1.00 |  |
| pareto | 10000 | parallel-1 | 0.034 | 0.000 | 1.00 | 1.00 |
| pareto | 10000 | parallel-2 | 0.034 | 0.002 | 1.00 | 1.00 |
| pareto | 10000 | parallel-4 | 0.034 | 0.000 | 1.00 | 1.00 |
| pareto | 10000 | parallel-8 | 0.034 | 0.000 | 1.00 | 1.00 |
| pareto | 10000 | parallel-12 | 0.034 | 0.000 | 1.00 | 1.00 |
| zipf | 10000 | std | 0.095 | 0.000 | 1.00 |  |
| zipf | 10000 | sequential | 0.095 | 0.000 | 1.00 |  |
| zipf | 10000 | parallel-1 | 0.095 | 0.000 | 1.00 | 1.00 |
| zipf | 10000 | parallel-2 | 0.095 | 0.000 | 1.00 | 1.00 |
| zipf | 10000 | parallel-4 | 0.095 | 0.001 | 1.00 | 1.00 |
| zipf | 10000 | parallel-8 | 0.095 | 0.000 | 1.00 | 1.00 |
| zipf | 10000 | parallel-12 | 0.095 | 0.001 | 1.00 | 1.00 |
| multimodal | 10000 | std | 0.103 | 0.000 | 1.00 |  |
| multimodal | 10000 | sequential | 0.103 | 0.000 | 1.00 |  |
| multimodal | 10000 | parallel-1 | 0.103 | 0.000 | 1.00 | 1.00 |
| multimodal | 10000 | parallel-2 | 0.103 | 0.001 | 1.00 | 1.00 |
| multimodal | 10000 | parallel-4 | 0.103 | 0.000 | 1.00 | 1.00 |
| multimodal | 10000 | parallel-8 | 0.103 | 0.000 | 1.00 | 1.00 |
| multimodal | 10000 | parallel-12 | 0.103 | 0.001 | 1.00 | 1.00 |
| duplicates | 10000 | std | 0.020 | 0.000 | 1.00 |  |
| duplicates | 10000 | sequential | 0.020 | 0.000 | 1.00 |  |
| duplicates | 10000 | parallel-1 | 0.020 | 0.000 | 1.00 | 1.00 |
| duplicates | 10000 | parallel-2 | 0.020 | 0.000 | 1.00 | 1.00 |
| duplicates | 10000 | parallel-4 | 0.020 | 0.000 | 1.00 | 1.00 |
| duplicates | 10000 | parallel-8 | 0.020 | 0.000 | 1.00 | 1.00 |
| duplicates | 10000 | parallel-12 | 0.020 | 0.000 | 1.00 | 1.00 |
| constant | 10000 | std | 0.004 | 0.000 | 1.00 |  |
| constant | 10000 | sequential | 0.004 | 0.000 | 1.00 |  |
| constant | 10000 | parallel-1 | 0.004 | 0.000 | 1.01 | 1.00 |
| constant | 10000 | parallel-2 | 0.004 | 0.000 | 1.01 | 1.00 |
| constant | 10000 | parallel-4 | 0.004 | 0.000 | 1.01 | 1.00 |
| constant | 10000 | parallel-8 | 0.004 | 0.000 | 1.01 | 1.00 |
| constant | 10000 | parallel-12 | 0.004 | 0.000 | 1.01 | 1.00 |
| clusters | 10000 | std | 0.045 | 0.000 | 1.00 |  |
| clusters | 10000 | sequential | 0.045 | 0.000 | 1.00 |  |
| clusters | 10000 | parallel-1 | 0.045 | 0.000 | 1.00 | 1.00 |
| clusters | 10000 | parallel-2 | 0.045 | 0.000 | 1.00 | 1.00 |
| clusters | 10000 | parallel-4 | 0.045 | 0.000 | 1.00 | 1.00 |
| clusters | 10000 | parallel-8 | 0.045 | 0.000 | 1.00 | 1.00 |
| clusters | 10000 | parallel-12 | 0.045 | 0.000 | 1.00 | 1.00 |
| sorted | 10000 | std | 0.004 | 0.000 | 1.00 |  |
| sorted | 10000 | sequential | 0.004 | 0.000 | 1.00 |  |
| sorted | 10000 | parallel-1 | 0.004 | 0.000 | 1.00 | 1.00 |
| sorted | 10000 | parallel-2 | 0.004 | 0.000 | 1.00 | 1.00 |
| sorted | 10000 | parallel-4 | 0.004 | 0.000 | 1.01 | 1.00 |
| sorted | 10000 | parallel-8 | 0.004 | 0.000 | 1.00 | 1.00 |
| sorted | 10000 | parallel-12 | 0.004 | 0.000 | 1.00 | 1.00 |
| reverse | 10000 | std | 0.005 | 0.000 | 1.00 |  |
| reverse | 10000 | sequential | 0.005 | 0.000 | 1.00 |  |
| reverse | 10000 | parallel-1 | 0.005 | 0.000 | 1.00 | 1.00 |
| reverse | 10000 | parallel-2 | 0.005 | 0.000 | 1.00 | 1.00 |
| reverse | 10000 | parallel-4 | 0.005 | 0.000 | 1.00 | 1.00 |
| reverse | 10000 | parallel-8 | 0.005 | 0.000 | 1.00 | 1.00 |
| reverse | 10000 | parallel-12 | 0.005 | 0.000 | 1.00 | 1.00 |
| uniform | 100000 | std | 1.592 | 0.091 | 1.00 |  |
| uniform | 100000 | sequential | 1.598 | 0.093 | 1.00 |  |
| uniform | 100000 | parallel-1 | 1.588 | 0.090 | 1.00 | 1.00 |
| uniform | 100000 | parallel-2 | 1.587 | 0.120 | 1.00 | 1.00 |
| uniform | 100000 | parallel-4 | 1.597 | 0.154 | 1.00 | 0.99 |
| uniform | 100000 | parallel-8 | 1.564 | 0.103 | 1.02 | 1.02 |
| uniform | 100000 | parallel-12 | 1.593 | 0.101 | 1.00 | 1.00 |
| log-uniform | 100000 | std | 1.512 | 0.009 | 1.00 |  |
| log-uniform | 100000 | sequential | 1.518 | 0.006 | 1.00 |  |
| log-uniform | 100000 | parallel-1 | 1.512 | 0.009 | 1.00 | 1.00 |
| log-uniform | 100000 | parallel-2 | 1.513 | 0.008 | 1.00 | 1.00 |
| log-uniform | 100000 | parallel-4 | 1.515 | 0.007 | 1.00 | 1.00 |
| log-uniform | 100000 | parallel-8 | 1.514 | 0.007 | 1.00 | 1.00 |
| log-uniform | 100000 | parallel-12 | 1.511 | 0.006 | 1.00 | 1.00 |
| normal | 100000 | std | 1.568 | 0.021 | 1.00 |  |
| normal | 100000 | sequential | 1.559 | 0.007 | 1.01 |  |
| normal | 100000 | parallel-1 | 1.564 | 0.015 | 1.00 | 1.00 |
| normal | 100000 | parallel-2 | 1.565 | 0.010 | 1.00 | 1.00 |
| normal | 100000 | parallel-4 | 1.573 | 0.047 | 1.00 | 0.99 |
| normal | 100000 | parallel-8 | 1.568 | 0.024 | 1.00 | 1.00 |
| normal | 100000 | parallel-12 | 1.563 | 0.012 | 1.00 | 1.00 |
| lognormal | 100000 | std | 1.528 | 0.047 | 1.00 |  |
| lognormal | 100000 | sequential | 1.530 | 0.056 | 1.00 |  |
| lognormal | 100000 | parallel-1 | 1.511 | 0.055 | 1.01 | 1.00 |
| lognormal | 100000 | parallel-2 | 1.547 | 0.046 | 0.99 | 0.98 |
| lognormal | 100000 | parallel-4 | 1.528 | 0.059 | 1.00 | 0.99 |
| lognormal | 100000 | parallel-8 | 1.518 | 0.039 | 1.01 | 1.00 |
| lognormal | 100000 | parallel-12 | 1.525 | 0.087 | 1.00 | 0.99 |
| exponential | 100000 | std | 1.514 | 0.011 | 1.00 |  |
| exponential | 100000 | sequential | 1.515 | 0.010 | 1.00 |  |
| exponential | 100000 | parallel-1 | 1.520 | 0.012 | 1.00 | 1.00 |
| exponential | 100000 | parallel-2 | 1.517 | 0.013 | 1.00 | 1.00 |
| exponential | 100000 | parallel-4 | 1.518 | 0.013 | 1.00 | 1.00 |
| exponential | 100000 | parallel-8 | 1.511 | 0.005 | 1.00 | 1.01 |
| exponential | 100000 | parallel-12 | 1.515 | 0.010 | 1.00 | 1.00 |
| pareto | 100000 | std | 0.360 | 0.010 | 1.00 |  |
| pareto | 100000 | sequential | 0.366 | 0.011 | 0.98 |  |
| pareto | 100000 | parallel-1 | 0.361 | 0.009 | 1.00 | 1.00 |
| pareto | 100000 | parallel-2 | 0.357 | 0.008 | 1.01 | 1.01 |
| pareto | 100000 | parallel-4 | 0.364 | 0.010 | 0.99 | 0.99 |
| pareto | 100000 | parallel-8 | 0.361 | 0.010 | 1.00 | 1.00 |
| pareto | 100000 | parallel-12 | 0.358 | 0.005 | 1.01 | 1.01 |
| zipf | 100000 | std | 1.146 | 0.004 | 1.00 |  |
| zipf | 100000 | sequential | 1.145 | 0.011 | 1.00 |  |
| zipf | 100000 | parallel-1 | 1.138 | 0.011 | 1.01 | 1.00 |
| zipf | 100000 | parallel-2 | 1.142 | 0.010 | 1.00 | 1.00 |
| zipf | 100000 | parallel-4 | 1.140 | 0.012 | 1.01 | 1.00 |
| zipf | 100000 | parallel-8 | 1.140 | 0.008 | 1.01 | 1.00 |
| zipf | 100000 | parallel-12 | 1.138 | 0.007 | 1.01 | 1.00 |
| multimodal | 100000 | std | 1.032 | 0.019 | 1.00 |  |
| multimodal | 100000 | sequential | 1.040 | 0.012 | 0.99 |  |
| multimodal | 100000 | parallel-1 | 1.038 | 0.011 | 0.99 | 1.00 |
| multimodal | 100000 | parallel-2 | 1.039 | 0.019 | 0.99 | 1.00 |
| multimodal | 100000 | parallel-4 | 1.046 | 0.058 | 0.99 | 0.99 |
| multimodal | 100000 | parallel-8 | 1.036 | 0.014 | 1.00 | 1.00 |
| multimodal | 100000 | parallel-12 | 1.031 | 0.018 | 1.00 | 1.01 |
| duplicates | 100000 | std | 0.246 | 0.013 | 1.00 |  |
| duplicates | 100000 | sequential | 0.249 | 0.007 | 0.99 |  |
| duplicates | 100000 | parallel-1 | 0.245 | 0.011 | 1.00 | 1.00 |
| duplicates | 100000 | parallel-2 | 0.241 | 0.010 | 1.02 | 1.02 |
| duplicates | 100000 | parallel-4 | 0.242 | 0.003 | 1.01 | 1.01 |
| duplicates | 100000 | parallel-8 | 0.246 | 0.012 | 1.00 | 1.00 |
| duplicates | 100000 | parallel-12 | 0.241 | 0.004 | 1.02 | 1.02 |
| constant | 100000 | std | 0.059 | 0.002 | 1.00 |  |
| constant | 100000 | sequential | 0.061 | 0.009 | 0.98 |  |
| constant | 100000 | parallel-1 | 0.062 | 0.009 | 0.96 | 1.00 |
| constant | 100000 | parallel-2 | 0.065 | 0.014 | 0.91 | 0.95 |
| constant | 100000 | parallel-4 | 0.059 | 0.009 | 1.00 | 1.04 |
| constant | 100000 | parallel-8 | 0.060 | 0.002 | 1.00 | 1.04 |
| constant | 100000 | parallel-12 | 0.060 | 0.006 | 0.99 | 1.04 |
| clusters | 100000 | std | 0.662 | 0.005 | 1.00 |  |
| clusters | 100000 | sequential | 0.664 | 0.009 | 1.00 |  |
| clusters | 100000 | parallel-1 | 0.663 | 0.010 | 1.00 | 1.00 |
| clusters | 100000 | parallel-2 | 0.662 | 0.001 | 1.00 | 1.00 |
| clusters | 100000 | parallel-4 | 0.663 | 0.002 | 1.00 | 1.00 |
| clusters | 100000 | parallel-8 | 0.662 | 0.003 | 1.00 | 1.00 |
| clusters | 100000 | parallel-12 | 0.662 | 0.002 | 1.00 | 1.00 |
| sorted | 100000 | std | 0.066 | 0.013 | 1.00 |  |
| sorted | 100000 | sequential | 0.059 | 0.001 | 1.12 |  |
| sorted | 100000 | parallel-1 | 0.059 | 0.010 | 1.12 | 1.00 |
| sorted | 100000 | parallel-2 | 0.060 | 0.007 | 1.11 | 0.99 |
| sorted | 100000 | parallel-4 | 0.058 | 0.001 | 1.13 | 1.01 |
| sorted | 100000 | parallel-8 | 0.063 | 0.012 | 1.04 | 0.93 |
| sorted | 100000 | parallel-12 | 0.060 | 0.013 | 1.09 | 0.97 |
| reverse | 100000 | std | 0.086 | 0.012 | 1.00 |  |
| reverse | 100000 | sequential | 0.082 | 0.002 | 1.05 |  |
| reverse | 100000 | parallel-1 | 0.082 | 0.001 | 1.06 | 1.00 |
| reverse | 100000 | parallel-2 | 0.082 | 0.012 | 1.05 | 0.99 |
| reverse | 100000 | parallel-4 | 0.082 | 0.001 | 1.05 | 1.00 |
| reverse | 100000 | parallel-8 | 0.082 | 0.000 | 1.05 | 1.00 |
| reverse | 100000 | parallel-12 | 0.083 | 0.010 | 1.04 | 0.99 |
| uniform | 1000000 | std | 18.521 | 0.408 | 1.00 |  |
| uniform | 1000000 | sequential | 61.129 | 1.126 | 0.30 |  |
| uniform | 1000000 | parallel-1 | 62.072 | 3.632 | 0.30 | 1.00 |
| uniform | 1000000 | parallel-2 | 32.855 | 1.250 | 0.56 | 1.89 |
| uniform | 1000000 | parallel-4 | 17.513 | 0.251 | 1.06 | 3.54 |
| uniform | 1000000 | parallel-8 | 13.594 | 1.153 | 1.36 | 4.57 |
| uniform | 1000000 | parallel-12 | 13.070 | 0.680 | 1.42 | 4.75 |
| log-uniform | 1000000 | std | 19.321 | 2.009 | 1.00 |  |
| log-uniform | 1000000 | sequential | 60.177 | 3.517 | 0.32 |  |
| log-uniform | 1000000 | parallel-1 | 60.424 | 2.119 | 0.32 | 1.00 |
| log-uniform | 1000000 | parallel-2 | 31.825 | 0.699 | 0.61 | 1.90 |
| log-uniform | 1000000 | parallel-4 | 17.468 | 2.035 | 1.11 | 3.46 |
| log-uniform | 1000000 | parallel-8 | 13.697 | 1.141 | 1.41 | 4.41 |
| log-uniform | 1000000 | parallel-12 | 12.823 | 0.542 | 1.51 | 4.71 |
| normal | 1000000 | std | 18.698 | 0.543 | 1.00 |  |
| normal | 1000000 | sequential | 62.325 | 3.490 | 0.30 |  |
| normal | 1000000 | parallel-1 | 60.768 | 2.672 | 0.31 | 1.00 |
| normal | 1000000 | parallel-2 | 33.364 | 2.554 | 0.56 | 1.82 |
| normal | 1000000 | parallel-4 | 17.439 | 0.833 | 1.07 | 3.48 |
| normal | 1000000 | parallel-8 | 13.737 | 0.440 | 1.36 | 4.42 |
| normal | 1000000 | parallel-12 | 12.377 | 0.386 | 1.51 | 4.91 |
| lognormal | 1000000 | std | 16.816 | 0.802 | 1.00 |  |
| lognormal | 1000000 | sequential | 58.562 | 2.756 | 0.29 |  |
| lognormal | 1000000 | parallel-1 | 59.247 | 1.007 | 0.28 | 1.00 |
| lognormal | 1000000 | parallel-2 | 31.497 | 0.724 | 0.53 | 1.88 |
| lognormal | 1000000 | parallel-4 | 17.126 | 0.354 | 0.98 | 3.46 |
| lognormal | 1000000 | parallel-8 | 13.794 | 1.079 | 1.22 | 4.30 |
| lognormal | 1000000 | parallel-12 | 12.236 | 0.429 | 1.37 | 4.84 |
| exponential | 1000000 | std | 18.604 | 0.553 | 1.00 |  |
| exponential | 1000000 | sequential | 60.041 | 2.060 | 0.31 |  |
| exponential | 1000000 | parallel-1 | 61.373 | 1.598 | 0.30 | 1.00 |
| exponential | 1000000 | parallel-2 | 32.053 | 1.229 | 0.58 | 1.91 |
| exponential | 1000000 | parallel-4 | 17.558 | 0.542 | 1.06 | 3.50 |
| exponential | 1000000 | parallel-8 | 13.387 | 0.829 | 1.39 | 4.58 |
| exponential | 1000000 | parallel-12 | 12.239 | 0.355 | 1.52 | 5.01 |
| pareto | 1000000 | std | 4.330 | 0.179 | 1.00 |  |
| pareto | 1000000 | sequential | 48.959 | 1.765 | 0.09 |  |
| pareto | 1000000 | parallel-1 | 50.142 | 2.532 | 0.09 | 1.00 |
| pareto | 1000000 | parallel-2 | 26.471 | 1.084 | 0.16 | 1.89 |
| pareto | 1000000 | parallel-4 | 15.176 | 1.008 | 0.29 | 3.30 |
| pareto | 1000000 | parallel-8 | 13.609 | 0.339 | 0.32 | 3.68 |
| pareto | 1000000 | parallel-12 | 12.741 | 0.944 | 0.34 | 3.94 |
| zipf | 1000000 | std | 12.505 | 0.348 | 1.00 |  |
| zipf | 1000000 | sequential | 85.390 | 1.952 | 0.15 |  |
| zipf | 1000000 | parallel-1 | 82.473 | 1.958 | 0.15 | 1.00 |
| zipf | 1000000 | parallel-2 | 44.303 | 0.533 | 0.28 | 1.86 |
| zipf | 1000000 | parallel-4 | 24.495 | 0.507 | 0.51 | 3.37 |
| zipf | 1000000 | parallel-8 | 20.049 | 3.195 | 0.62 | 4.11 |
| zipf | 1000000 | parallel-12 | 16.994 | 1.026 | 0.74 | 4.85 |
| multimodal | 1000000 | std | 11.984 | 0.967 | 1.00 |  |
| multimodal | 1000000 | sequential | 91.211 | 3.711 | 0.13 |  |
| multimodal | 1000000 | parallel-1 | 93.607 | 5.532 | 0.13 | 1.00 |
| multimodal | 1000000 | parallel-2 | 49.456 | 1.583 | 0.24 | 1.89 |
| multimodal | 1000000 | parallel-4 | 27.116 | 1.498 | 0.44 | 3.45 |
| multimodal | 1000000 | parallel-8 | 20.266 | 1.628 | 0.59 | 4.62 |
| multimodal | 1000000 | parallel-12 | 19.118 | 1.004 | 0.63 | 4.90 |
| duplicates | 1000000 | std | 2.953 | 0.187 | 1.00 |  |
| duplicates | 1000000 | sequential | 63.884 | 3.270 | 0.05 |  |
| duplicates | 1000000 | parallel-1 | 63.307 | 1.082 | 0.05 | 1.00 |
| duplicates | 1000000 | parallel-2 | 34.034 | 0.583 | 0.09 | 1.86 |
| duplicates | 1000000 | parallel-4 | 20.303 | 1.289 | 0.15 | 3.12 |
| duplicates | 1000000 | parallel-8 | 16.827 | 1.951 | 0.18 | 3.76 |
| duplicates | 1000000 | parallel-12 | 14.919 | 1.361 | 0.20 | 4.24 |
| constant | 1000000 | std | 0.682 | 0.025 | 1.00 |  |
| constant | 1000000 | sequential | 1.336 | 0.010 | 0.51 |  |
| constant | 1000000 | parallel-1 | 1.686 | 0.019 | 0.40 | 1.00 |
| constant | 1000000 | parallel-2 | 0.951 | 0.034 | 0.72 | 1.77 |
| constant | 1000000 | parallel-4 | 0.673 | 0.039 | 1.01 | 2.50 |
| constant | 1000000 | parallel-8 | 0.669 | 0.043 | 1.02 | 2.52 |
| constant | 1000000 | parallel-12 | 0.697 | 0.074 | 0.98 | 2.42 |
| clusters | 1000000 | std | 8.058 | 0.444 | 1.00 |  |
| clusters | 1000000 | sequential | 79.302 | 1.726 | 0.10 |  |
| clusters | 1000000 | parallel-1 | 81.117 | 3.350 | 0.10 | 1.00 |
| clusters | 1000000 | parallel-2 | 43.682 | 3.798 | 0.18 | 1.86 |
| clusters | 1000000 | parallel-4 | 23.382 | 0.956 | 0.34 | 3.47 |
| clusters | 1000000 | parallel-8 | 17.935 | 1.651 | 0.45 | 4.52 |
| clusters | 1000000 | parallel-12 | 16.673 | 0.866 | 0.48 | 4.87 |
| sorted | 1000000 | std | 0.677 | 0.037 | 1.00 |  |
| sorted | 1000000 | sequential | 1.601 | 0.024 | 0.42 |  |
| sorted | 1000000 | parallel-1 | 2.078 | 0.034 | 0.33 | 1.00 |
| sorted | 1000000 | parallel-2 | 1.149 | 0.030 | 0.59 | 1.81 |
| sorted | 1000000 | parallel-4 | 0.932 | 0.046 | 0.73 | 2.23 |
| sorted | 1000000 | parallel-8 | 0.731 | 0.066 | 0.93 | 2.84 |
| sorted | 1000000 | parallel-12 | 0.744 | 0.077 | 0.91 | 2.79 |
| reverse | 1000000 | std | 1.426 | 0.049 | 1.00 |  |
| reverse | 1000000 | sequential | 2.334 | 0.042 | 0.61 |  |
| reverse | 1000000 | parallel-1 | 2.817 | 0.057 | 0.51 | 1.00 |
| reverse | 1000000 | parallel-2 | 1.886 | 0.079 | 0.76 | 1.49 |
| reverse | 1000000 | parallel-4 | 1.484 | 0.064 | 0.96 | 1.90 |
| reverse | 1000000 | parallel-8 | 1.430 | 0.108 | 1.00 | 1.97 |
| reverse | 1000000 | parallel-12 | 1.514 | 0.117 | 0.94 | 1.86 |
| uniform | 10000000 | std | 238.196 | 5.110 | 1.00 |  |
| uniform | 10000000 | sequential | 574.840 | 11.281 | 0.41 |  |
| uniform | 10000000 | parallel-1 | 575.107 | 24.175 | 0.41 | 1.00 |
| uniform | 10000000 | parallel-2 | 326.844 | 4.157 | 0.73 | 1.76 |
| uniform | 10000000 | parallel-4 | 192.972 | 6.815 | 1.23 | 2.98 |
| uniform | 10000000 | parallel-8 | 144.656 | 3.399 | 1.65 | 3.98 |
| uniform | 10000000 | parallel-12 | 140.274 | 2.048 | 1.70 | 4.10 |
| log-uniform | 10000000 | std | 237.128 | 10.640 | 1.00 |  |
| log-uniform | 10000000 | sequential | 569.778 | 6.702 | 0.42 |  |
| log-uniform | 10000000 | parallel-1 | 569.814 | 6.428 | 0.42 | 1.00 |
| log-uniform | 10000000 | parallel-2 | 331.078 | 10.610 | 0.72 | 1.72 |
| log-uniform | 10000000 | parallel-4 | 188.714 | 11.502 | 1.26 | 3.02 |
| log-uniform | 10000000 | parallel-8 | 145.336 | 3.747 | 1.63 | 3.92 |
| log-uniform | 10000000 | parallel-12 | 139.456 | 1.965 | 1.70 | 4.09 |
| normal | 10000000 | std | 238.443 | 10.071 | 1.00 |  |
| normal | 10000000 | sequential | 581.167 | 14.420 | 0.41 |  |
| normal | 10000000 | parallel-1 | 580.142 | 10.991 | 0.41 | 1.00 |
| normal | 10000000 | parallel-2 | 321.176 | 7.704 | 0.74 | 1.81 |
| normal | 10000000 | parallel-4 | 188.202 | 5.069 | 1.27 | 3.08 |
| normal | 10000000 | parallel-8 | 145.494 | 4.673 | 1.64 | 3.99 |
| normal | 10000000 | parallel-12 | 136.033 | 8.592 | 1.75 | 4.26 |
| lognormal | 10000000 | std | 184.224 | 5.738 | 1.00 |  |
| lognormal | 10000000 | sequential | 563.123 | 11.538 | 0.33 |  |
| lognormal | 10000000 | parallel-1 | 572.446 | 9.790 | 0.32 | 1.00 |
| lognormal | 10000000 | parallel-2 | 311.978 | 4.071 | 0.59 | 1.83 |
| lognormal | 10000000 | parallel-4 | 184.448 | 3.342 | 1.00 | 3.10 |
| lognormal | 10000000 | parallel-8 | 138.639 | 7.819 | 1.33 | 4.13 |
| lognormal | 10000000 | parallel-12 | 130.845 | 2.973 | 1.41 | 4.38 |
| exponential | 10000000 | std | 236.160 | 10.220 | 1.00 |  |
| exponential | 10000000 | sequential | 785.471 | 23.535 | 0.30 |  |
| exponential | 10000000 | parallel-1 | 797.147 | 16.532 | 0.30 | 1.00 |
| exponential | 10000000 | parallel-2 | 425.456 | 5.158 | 0.56 | 1.87 |
| exponential | 10000000 | parallel-4 | 242.489 | 7.303 | 0.97 | 3.29 |
| exponential | 10000000 | parallel-8 | 180.229 | 4.593 | 1.31 | 4.42 |
| exponential | 10000000 | parallel-12 | 167.210 | 7.729 | 1.41 | 4.77 |
| pareto | 10000000 | std | 57.069 | 2.533 | 1.00 |  |
| pareto | 10000000 | sequential | 492.247 | 6.493 | 0.12 |  |
| pareto | 10000000 | parallel-1 | 495.241 | 9.295 | 0.12 | 1.00 |
| pareto | 10000000 | parallel-2 | 277.628 | 3.836 | 0.21 | 1.78 |
| pareto | 10000000 | parallel-4 | 167.869 | 2.805 | 0.34 | 2.95 |
| pareto | 10000000 | parallel-8 | 125.695 | 1.008 | 0.45 | 3.94 |
| pareto | 10000000 | parallel-12 | 120.095 | 2.377 | 0.48 | 4.12 |
| zipf | 10000000 | std | 154.129 | 5.202 | 1.00 |  |
| zipf | 10000000 | sequential | 814.513 | 9.667 | 0.19 |  |
| zipf | 10000000 | parallel-1 | 823.285 | 7.860 | 0.19 | 1.00 |
| zipf | 10000000 | parallel-2 | 438.248 | 6.385 | 0.35 | 1.88 |
| zipf | 10000000 | parallel-4 | 247.831 | 5.515 | 0.62 | 3.32 |
| zipf | 10000000 | parallel-8 | 178.155 | 4.065 | 0.87 | 4.62 |
| zipf | 10000000 | parallel-12 | 164.912 | 4.526 | 0.93 | 4.99 |
| multimodal | 10000000 | std | 157.689 | 8.609 | 1.00 |  |
| multimodal | 10000000 | sequential | 882.456 | 6.619 | 0.18 |  |
| multimodal | 10000000 | parallel-1 | 903.694 | 21.728 | 0.17 | 1.00 |
| multimodal | 10000000 | parallel-2 | 503.804 | 10.891 | 0.31 | 1.79 |
| multimodal | 10000000 | parallel-4 | 279.117 | 13.201 | 0.56 | 3.24 |
| multimodal | 10000000 | parallel-8 | 192.184 | 4.015 | 0.82 | 4.70 |
| multimodal | 10000000 | parallel-12 | 169.384 | 6.593 | 0.93 | 5.34 |
| duplicates | 10000000 | std | 39.003 | 0.751 | 1.00 |  |
| duplicates | 10000000 | sequential | 618.305 | 11.601 | 0.06 |  |
| duplicates | 10000000 | parallel-1 | 639.556 | 9.970 | 0.06 | 1.00 |
| duplicates | 10000000 | parallel-2 | 365.522 | 7.058 | 0.11 | 1.75 |
| duplicates | 10000000 | parallel-4 | 218.736 | 4.447 | 0.18 | 2.92 |
| duplicates | 10000000 | parallel-8 | 158.278 | 4.252 | 0.25 | 4.04 |
| duplicates | 10000000 | parallel-12 | 136.118 | 4.348 | 0.29 | 4.70 |
| constant | 10000000 | std | 6.879 | 0.186 | 1.00 |  |
| constant | 10000000 | sequential | 13.512 | 0.172 | 0.51 |  |
| constant | 10000000 | parallel-1 | 16.303 | 0.342 | 0.42 | 1.00 |
| constant | 10000000 | parallel-2 | 8.519 | 0.126 | 0.81 | 1.91 |
| constant | 10000000 | parallel-4 | 4.902 | 0.254 | 1.40 | 3.33 |
| constant | 10000000 | parallel-8 | 4.851 | 0.242 | 1.42 | 3.36 |
| constant | 10000000 | parallel-12 | 4.764 | 0.441 | 1.44 | 3.42 |
| clusters | 10000000 | std | 105.735 | 5.358 | 1.00 |  |
| clusters | 10000000 | sequential | 800.686 | 11.473 | 0.13 |  |
| clusters | 10000000 | parallel-1 | 785.687 | 24.966 | 0.13 | 1.00 |
| clusters | 10000000 | parallel-2 | 432.186 | 4.175 | 0.24 | 1.82 |
| clusters | 10000000 | parallel-4 | 246.210 | 3.923 | 0.43 | 3.19 |
| clusters | 10000000 | parallel-8 | 171.559 | 5.096 | 0.62 | 4.58 |
| clusters | 10000000 | parallel-12 | 156.034 | 6.255 | 0.68 | 5.04 |
| sorted | 10000000 | std | 6.972 | 0.102 | 1.00 |  |
| sorted | 10000000 | sequential | 16.119 | 0.351 | 0.43 |  |
| sorted | 10000000 | parallel-1 | 20.015 | 0.838 | 0.35 | 1.00 |
| sorted | 10000000 | parallel-2 | 10.498 | 0.484 | 0.66 | 1.91 |
| sorted | 10000000 | parallel-4 | 5.876 | 1.114 | 1.19 | 3.41 |
| sorted | 10000000 | parallel-8 | 5.105 | 0.092 | 1.37 | 3.92 |
| sorted | 10000000 | parallel-12 | 4.889 | 0.203 | 1.43 | 4.09 |
| reverse | 10000000 | std | 17.602 | 0.919 | 1.00 |  |
| reverse | 10000000 | sequential | 26.858 | 0.380 | 0.66 |  |
| reverse | 10000000 | parallel-1 | 31.070 | 0.748 | 0.57 | 1.00 |
| reverse | 10000000 | parallel-2 | 21.384 | 0.416 | 0.82 | 1.45 |
| reverse | 10000000 | parallel-4 | 16.800 | 2.719 | 1.05 | 1.85 |
| reverse | 10000000 | parallel-8 | 15.320 | 1.412 | 1.15 | 2.03 |
| reverse | 10000000 | parallel-12 | 15.232 | 0.574 | 1.16 | 2.04 |
