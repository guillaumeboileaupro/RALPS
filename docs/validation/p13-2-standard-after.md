| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over 1 worker |
|---|---:|---|---:|---:|---:|---:|
| uniform | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| uniform | 1000 | sequential | 0.009 | 0.000 | 1.00 |  |
| uniform | 1000 | parallel-1 | 0.009 | 0.000 | 1.01 | 1.00 |
| uniform | 1000 | parallel-2 | 0.009 | 0.000 | 1.01 | 1.00 |
| uniform | 1000 | parallel-4 | 0.009 | 0.000 | 1.00 | 0.99 |
| uniform | 1000 | parallel-8 | 0.009 | 0.000 | 1.01 | 1.00 |
| uniform | 1000 | parallel-12 | 0.009 | 0.000 | 1.00 | 1.00 |
| log-uniform | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| log-uniform | 1000 | sequential | 0.009 | 0.000 | 0.99 |  |
| log-uniform | 1000 | parallel-1 | 0.009 | 0.000 | 1.00 | 1.00 |
| log-uniform | 1000 | parallel-2 | 0.009 | 0.000 | 1.00 | 1.00 |
| log-uniform | 1000 | parallel-4 | 0.009 | 0.000 | 1.00 | 1.00 |
| log-uniform | 1000 | parallel-8 | 0.009 | 0.000 | 0.99 | 1.00 |
| log-uniform | 1000 | parallel-12 | 0.009 | 0.000 | 0.99 | 1.00 |
| normal | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| normal | 1000 | sequential | 0.009 | 0.000 | 1.00 |  |
| normal | 1000 | parallel-1 | 0.009 | 0.000 | 1.00 | 1.00 |
| normal | 1000 | parallel-2 | 0.009 | 0.000 | 1.00 | 1.00 |
| normal | 1000 | parallel-4 | 0.009 | 0.000 | 1.00 | 1.00 |
| normal | 1000 | parallel-8 | 0.009 | 0.000 | 1.00 | 1.00 |
| normal | 1000 | parallel-12 | 0.009 | 0.000 | 1.00 | 1.00 |
| lognormal | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| lognormal | 1000 | sequential | 0.009 | 0.000 | 1.00 |  |
| lognormal | 1000 | parallel-1 | 0.009 | 0.000 | 1.00 | 1.00 |
| lognormal | 1000 | parallel-2 | 0.009 | 0.000 | 1.00 | 1.00 |
| lognormal | 1000 | parallel-4 | 0.009 | 0.000 | 1.00 | 1.00 |
| lognormal | 1000 | parallel-8 | 0.009 | 0.000 | 1.00 | 1.00 |
| lognormal | 1000 | parallel-12 | 0.009 | 0.000 | 1.00 | 1.00 |
| exponential | 1000 | std | 0.009 | 0.000 | 1.00 |  |
| exponential | 1000 | sequential | 0.009 | 0.000 | 1.00 |  |
| exponential | 1000 | parallel-1 | 0.009 | 0.000 | 1.01 | 1.00 |
| exponential | 1000 | parallel-2 | 0.009 | 0.000 | 1.01 | 1.00 |
| exponential | 1000 | parallel-4 | 0.009 | 0.000 | 1.00 | 1.00 |
| exponential | 1000 | parallel-8 | 0.009 | 0.000 | 1.00 | 1.00 |
| exponential | 1000 | parallel-12 | 0.009 | 0.000 | 1.00 | 1.00 |
| pareto | 1000 | std | 0.004 | 0.000 | 1.00 |  |
| pareto | 1000 | sequential | 0.004 | 0.000 | 1.00 |  |
| pareto | 1000 | parallel-1 | 0.004 | 0.000 | 1.00 | 1.00 |
| pareto | 1000 | parallel-2 | 0.004 | 0.000 | 1.00 | 1.00 |
| pareto | 1000 | parallel-4 | 0.004 | 0.000 | 1.00 | 1.01 |
| pareto | 1000 | parallel-8 | 0.004 | 0.000 | 1.00 | 1.00 |
| pareto | 1000 | parallel-12 | 0.004 | 0.000 | 1.00 | 1.00 |
| zipf | 1000 | std | 0.008 | 0.000 | 1.00 |  |
| zipf | 1000 | sequential | 0.008 | 0.000 | 1.00 |  |
| zipf | 1000 | parallel-1 | 0.008 | 0.000 | 1.00 | 1.00 |
| zipf | 1000 | parallel-2 | 0.008 | 0.000 | 1.00 | 1.00 |
| zipf | 1000 | parallel-4 | 0.008 | 0.000 | 1.00 | 1.00 |
| zipf | 1000 | parallel-8 | 0.008 | 0.000 | 1.00 | 1.00 |
| zipf | 1000 | parallel-12 | 0.008 | 0.000 | 1.00 | 1.00 |
| multimodal | 1000 | std | 0.008 | 0.002 | 1.00 |  |
| multimodal | 1000 | sequential | 0.008 | 0.001 | 1.00 |  |
| multimodal | 1000 | parallel-1 | 0.008 | 0.000 | 1.00 | 1.00 |
| multimodal | 1000 | parallel-2 | 0.008 | 0.000 | 1.00 | 1.00 |
| multimodal | 1000 | parallel-4 | 0.008 | 0.001 | 1.00 | 1.00 |
| multimodal | 1000 | parallel-8 | 0.008 | 0.000 | 1.00 | 1.00 |
| multimodal | 1000 | parallel-12 | 0.008 | 0.000 | 1.00 | 1.00 |
| duplicates | 1000 | std | 0.003 | 0.000 | 1.00 |  |
| duplicates | 1000 | sequential | 0.003 | 0.000 | 0.99 |  |
| duplicates | 1000 | parallel-1 | 0.003 | 0.000 | 1.01 | 1.00 |
| duplicates | 1000 | parallel-2 | 0.003 | 0.000 | 1.00 | 1.00 |
| duplicates | 1000 | parallel-4 | 0.003 | 0.000 | 1.00 | 1.00 |
| duplicates | 1000 | parallel-8 | 0.003 | 0.000 | 1.00 | 0.99 |
| duplicates | 1000 | parallel-12 | 0.003 | 0.000 | 1.01 | 1.00 |
| constant | 1000 | std | 0.000 | 0.000 | 1.00 |  |
| constant | 1000 | sequential | 0.000 | 0.000 | 0.99 |  |
| constant | 1000 | parallel-1 | 0.000 | 0.000 | 1.04 | 1.00 |
| constant | 1000 | parallel-2 | 0.000 | 0.000 | 1.05 | 1.00 |
| constant | 1000 | parallel-4 | 0.000 | 0.000 | 1.04 | 1.00 |
| constant | 1000 | parallel-8 | 0.000 | 0.000 | 1.04 | 1.00 |
| constant | 1000 | parallel-12 | 0.000 | 0.000 | 1.05 | 1.00 |
| clusters | 1000 | std | 0.005 | 0.000 | 1.00 |  |
| clusters | 1000 | sequential | 0.005 | 0.000 | 1.00 |  |
| clusters | 1000 | parallel-1 | 0.005 | 0.000 | 1.01 | 1.00 |
| clusters | 1000 | parallel-2 | 0.005 | 0.000 | 1.00 | 1.00 |
| clusters | 1000 | parallel-4 | 0.005 | 0.000 | 1.01 | 1.00 |
| clusters | 1000 | parallel-8 | 0.005 | 0.000 | 1.00 | 0.99 |
| clusters | 1000 | parallel-12 | 0.005 | 0.000 | 1.01 | 1.00 |
| sorted | 1000 | std | 0.000 | 0.000 | 1.00 |  |
| sorted | 1000 | sequential | 0.000 | 0.000 | 0.99 |  |
| sorted | 1000 | parallel-1 | 0.000 | 0.000 | 1.04 | 1.00 |
| sorted | 1000 | parallel-2 | 0.000 | 0.000 | 1.05 | 1.01 |
| sorted | 1000 | parallel-4 | 0.000 | 0.000 | 1.03 | 1.00 |
| sorted | 1000 | parallel-8 | 0.000 | 0.000 | 1.02 | 0.98 |
| sorted | 1000 | parallel-12 | 0.000 | 0.000 | 1.05 | 1.01 |
| reverse | 1000 | std | 0.001 | 0.000 | 1.00 |  |
| reverse | 1000 | sequential | 0.001 | 0.000 | 0.99 |  |
| reverse | 1000 | parallel-1 | 0.001 | 0.000 | 1.03 | 1.00 |
| reverse | 1000 | parallel-2 | 0.001 | 0.000 | 1.03 | 1.00 |
| reverse | 1000 | parallel-4 | 0.001 | 0.000 | 1.02 | 0.99 |
| reverse | 1000 | parallel-8 | 0.001 | 0.000 | 1.03 | 1.00 |
| reverse | 1000 | parallel-12 | 0.001 | 0.000 | 1.03 | 1.00 |
| uniform | 10000 | std | 0.138 | 0.013 | 1.00 |  |
| uniform | 10000 | sequential | 0.135 | 0.023 | 1.02 |  |
| uniform | 10000 | parallel-1 | 0.135 | 0.015 | 1.02 | 1.00 |
| uniform | 10000 | parallel-2 | 0.135 | 0.017 | 1.02 | 1.00 |
| uniform | 10000 | parallel-4 | 0.136 | 0.009 | 1.01 | 1.00 |
| uniform | 10000 | parallel-8 | 0.137 | 0.006 | 1.00 | 0.99 |
| uniform | 10000 | parallel-12 | 0.137 | 0.013 | 1.00 | 0.99 |
| log-uniform | 10000 | std | 0.131 | 0.001 | 1.00 |  |
| log-uniform | 10000 | sequential | 0.131 | 0.001 | 1.00 |  |
| log-uniform | 10000 | parallel-1 | 0.131 | 0.003 | 1.00 | 1.00 |
| log-uniform | 10000 | parallel-2 | 0.131 | 0.004 | 1.00 | 1.00 |
| log-uniform | 10000 | parallel-4 | 0.131 | 0.007 | 1.00 | 1.00 |
| log-uniform | 10000 | parallel-8 | 0.131 | 0.001 | 1.00 | 1.00 |
| log-uniform | 10000 | parallel-12 | 0.131 | 0.001 | 1.00 | 1.00 |
| normal | 10000 | std | 0.125 | 0.006 | 1.00 |  |
| normal | 10000 | sequential | 0.122 | 0.006 | 1.02 |  |
| normal | 10000 | parallel-1 | 0.124 | 0.008 | 1.01 | 1.00 |
| normal | 10000 | parallel-2 | 0.123 | 0.007 | 1.02 | 1.01 |
| normal | 10000 | parallel-4 | 0.123 | 0.006 | 1.02 | 1.01 |
| normal | 10000 | parallel-8 | 0.122 | 0.007 | 1.03 | 1.02 |
| normal | 10000 | parallel-12 | 0.123 | 0.006 | 1.02 | 1.01 |
| lognormal | 10000 | std | 0.120 | 0.000 | 1.00 |  |
| lognormal | 10000 | sequential | 0.120 | 0.001 | 1.00 |  |
| lognormal | 10000 | parallel-1 | 0.120 | 0.001 | 1.00 | 1.00 |
| lognormal | 10000 | parallel-2 | 0.120 | 0.003 | 1.00 | 1.00 |
| lognormal | 10000 | parallel-4 | 0.120 | 0.001 | 1.00 | 1.00 |
| lognormal | 10000 | parallel-8 | 0.120 | 0.001 | 1.00 | 1.00 |
| lognormal | 10000 | parallel-12 | 0.120 | 0.000 | 1.00 | 1.00 |
| exponential | 10000 | std | 0.199 | 0.001 | 1.00 |  |
| exponential | 10000 | sequential | 0.200 | 0.002 | 0.99 |  |
| exponential | 10000 | parallel-1 | 0.200 | 0.001 | 1.00 | 1.00 |
| exponential | 10000 | parallel-2 | 0.199 | 0.001 | 1.00 | 1.01 |
| exponential | 10000 | parallel-4 | 0.200 | 0.003 | 1.00 | 1.00 |
| exponential | 10000 | parallel-8 | 0.200 | 0.002 | 0.99 | 1.00 |
| exponential | 10000 | parallel-12 | 0.200 | 0.001 | 1.00 | 1.00 |
| pareto | 10000 | std | 0.034 | 0.000 | 1.00 |  |
| pareto | 10000 | sequential | 0.034 | 0.000 | 1.00 |  |
| pareto | 10000 | parallel-1 | 0.034 | 0.000 | 1.00 | 1.00 |
| pareto | 10000 | parallel-2 | 0.034 | 0.000 | 1.00 | 1.00 |
| pareto | 10000 | parallel-4 | 0.034 | 0.000 | 1.00 | 1.00 |
| pareto | 10000 | parallel-8 | 0.034 | 0.000 | 1.00 | 1.00 |
| pareto | 10000 | parallel-12 | 0.034 | 0.001 | 1.00 | 1.00 |
| zipf | 10000 | std | 0.098 | 0.000 | 1.00 |  |
| zipf | 10000 | sequential | 0.098 | 0.001 | 1.00 |  |
| zipf | 10000 | parallel-1 | 0.098 | 0.001 | 1.00 | 1.00 |
| zipf | 10000 | parallel-2 | 0.098 | 0.000 | 1.00 | 1.00 |
| zipf | 10000 | parallel-4 | 0.098 | 0.001 | 1.00 | 1.00 |
| zipf | 10000 | parallel-8 | 0.098 | 0.001 | 1.00 | 1.00 |
| zipf | 10000 | parallel-12 | 0.098 | 0.000 | 1.00 | 1.00 |
| multimodal | 10000 | std | 0.111 | 0.017 | 1.00 |  |
| multimodal | 10000 | sequential | 0.106 | 0.004 | 1.05 |  |
| multimodal | 10000 | parallel-1 | 0.106 | 0.009 | 1.05 | 1.00 |
| multimodal | 10000 | parallel-2 | 0.106 | 0.005 | 1.05 | 1.00 |
| multimodal | 10000 | parallel-4 | 0.106 | 0.006 | 1.05 | 1.00 |
| multimodal | 10000 | parallel-8 | 0.110 | 0.006 | 1.02 | 0.97 |
| multimodal | 10000 | parallel-12 | 0.107 | 0.007 | 1.04 | 0.99 |
| duplicates | 10000 | std | 0.023 | 0.001 | 1.00 |  |
| duplicates | 10000 | sequential | 0.023 | 0.001 | 1.00 |  |
| duplicates | 10000 | parallel-1 | 0.023 | 0.001 | 1.00 | 1.00 |
| duplicates | 10000 | parallel-2 | 0.023 | 0.001 | 1.00 | 1.00 |
| duplicates | 10000 | parallel-4 | 0.023 | 0.001 | 1.00 | 1.00 |
| duplicates | 10000 | parallel-8 | 0.023 | 0.001 | 1.00 | 1.00 |
| duplicates | 10000 | parallel-12 | 0.023 | 0.001 | 1.00 | 1.00 |
| constant | 10000 | std | 0.005 | 0.001 | 1.00 |  |
| constant | 10000 | sequential | 0.006 | 0.003 | 0.84 |  |
| constant | 10000 | parallel-1 | 0.006 | 0.002 | 0.87 | 1.00 |
| constant | 10000 | parallel-2 | 0.005 | 0.001 | 1.04 | 1.19 |
| constant | 10000 | parallel-4 | 0.005 | 0.004 | 1.02 | 1.17 |
| constant | 10000 | parallel-8 | 0.006 | 0.003 | 0.92 | 1.05 |
| constant | 10000 | parallel-12 | 0.005 | 0.003 | 1.00 | 1.15 |
| clusters | 10000 | std | 0.064 | 0.021 | 1.00 |  |
| clusters | 10000 | sequential | 0.059 | 0.012 | 1.08 |  |
| clusters | 10000 | parallel-1 | 0.055 | 0.007 | 1.17 | 1.00 |
| clusters | 10000 | parallel-2 | 0.060 | 0.013 | 1.07 | 0.92 |
| clusters | 10000 | parallel-4 | 0.059 | 0.010 | 1.08 | 0.92 |
| clusters | 10000 | parallel-8 | 0.056 | 0.008 | 1.14 | 0.97 |
| clusters | 10000 | parallel-12 | 0.055 | 0.007 | 1.16 | 0.99 |
| sorted | 10000 | std | 0.004 | 0.000 | 1.00 |  |
| sorted | 10000 | sequential | 0.004 | 0.000 | 1.00 |  |
| sorted | 10000 | parallel-1 | 0.004 | 0.000 | 1.01 | 1.00 |
| sorted | 10000 | parallel-2 | 0.004 | 0.000 | 1.01 | 1.00 |
| sorted | 10000 | parallel-4 | 0.004 | 0.000 | 1.00 | 1.00 |
| sorted | 10000 | parallel-8 | 0.004 | 0.000 | 1.00 | 1.00 |
| sorted | 10000 | parallel-12 | 0.004 | 0.000 | 1.01 | 1.00 |
| reverse | 10000 | std | 0.006 | 0.000 | 1.00 |  |
| reverse | 10000 | sequential | 0.006 | 0.000 | 1.00 |  |
| reverse | 10000 | parallel-1 | 0.006 | 0.000 | 1.01 | 1.00 |
| reverse | 10000 | parallel-2 | 0.006 | 0.000 | 1.00 | 1.00 |
| reverse | 10000 | parallel-4 | 0.006 | 0.000 | 1.01 | 1.00 |
| reverse | 10000 | parallel-8 | 0.006 | 0.000 | 1.01 | 1.00 |
| reverse | 10000 | parallel-12 | 0.006 | 0.000 | 1.01 | 1.01 |
| uniform | 100000 | std | 1.585 | 0.188 | 1.00 |  |
| uniform | 100000 | sequential | 1.620 | 0.197 | 0.98 |  |
| uniform | 100000 | parallel-1 | 1.584 | 0.190 | 1.00 | 1.00 |
| uniform | 100000 | parallel-2 | 1.606 | 0.172 | 0.99 | 0.99 |
| uniform | 100000 | parallel-4 | 1.651 | 0.192 | 0.96 | 0.96 |
| uniform | 100000 | parallel-8 | 1.612 | 0.221 | 0.98 | 0.98 |
| uniform | 100000 | parallel-12 | 1.654 | 0.191 | 0.96 | 0.96 |
| log-uniform | 100000 | std | 1.568 | 0.105 | 1.00 |  |
| log-uniform | 100000 | sequential | 1.615 | 0.072 | 0.97 |  |
| log-uniform | 100000 | parallel-1 | 1.663 | 0.136 | 0.94 | 1.00 |
| log-uniform | 100000 | parallel-2 | 1.597 | 0.110 | 0.98 | 1.04 |
| log-uniform | 100000 | parallel-4 | 1.653 | 0.141 | 0.95 | 1.01 |
| log-uniform | 100000 | parallel-8 | 1.583 | 0.084 | 0.99 | 1.05 |
| log-uniform | 100000 | parallel-12 | 1.624 | 0.191 | 0.97 | 1.02 |
| normal | 100000 | std | 1.576 | 0.169 | 1.00 |  |
| normal | 100000 | sequential | 1.580 | 0.168 | 1.00 |  |
| normal | 100000 | parallel-1 | 1.550 | 0.073 | 1.02 | 1.00 |
| normal | 100000 | parallel-2 | 1.573 | 0.138 | 1.00 | 0.99 |
| normal | 100000 | parallel-4 | 1.598 | 0.108 | 0.99 | 0.97 |
| normal | 100000 | parallel-8 | 1.570 | 0.148 | 1.00 | 0.99 |
| normal | 100000 | parallel-12 | 1.561 | 0.140 | 1.01 | 0.99 |
| lognormal | 100000 | std | 1.571 | 0.174 | 1.00 |  |
| lognormal | 100000 | sequential | 1.582 | 0.132 | 0.99 |  |
| lognormal | 100000 | parallel-1 | 1.620 | 0.187 | 0.97 | 1.00 |
| lognormal | 100000 | parallel-2 | 1.596 | 0.096 | 0.98 | 1.01 |
| lognormal | 100000 | parallel-4 | 1.570 | 0.134 | 1.00 | 1.03 |
| lognormal | 100000 | parallel-8 | 1.575 | 0.139 | 1.00 | 1.03 |
| lognormal | 100000 | parallel-12 | 1.600 | 0.146 | 0.98 | 1.01 |
| exponential | 100000 | std | 1.611 | 0.168 | 1.00 |  |
| exponential | 100000 | sequential | 1.580 | 0.075 | 1.02 |  |
| exponential | 100000 | parallel-1 | 1.640 | 0.152 | 0.98 | 1.00 |
| exponential | 100000 | parallel-2 | 1.586 | 0.118 | 1.02 | 1.03 |
| exponential | 100000 | parallel-4 | 1.614 | 0.102 | 1.00 | 1.02 |
| exponential | 100000 | parallel-8 | 1.586 | 0.136 | 1.02 | 1.03 |
| exponential | 100000 | parallel-12 | 1.575 | 0.119 | 1.02 | 1.04 |
| pareto | 100000 | std | 0.385 | 0.016 | 1.00 |  |
| pareto | 100000 | sequential | 0.382 | 0.015 | 1.01 |  |
| pareto | 100000 | parallel-1 | 0.376 | 0.025 | 1.02 | 1.00 |
| pareto | 100000 | parallel-2 | 0.383 | 0.031 | 1.01 | 0.98 |
| pareto | 100000 | parallel-4 | 0.380 | 0.008 | 1.01 | 0.99 |
| pareto | 100000 | parallel-8 | 0.381 | 0.032 | 1.01 | 0.99 |
| pareto | 100000 | parallel-12 | 0.382 | 0.027 | 1.01 | 0.99 |
| zipf | 100000 | std | 1.347 | 0.195 | 1.00 |  |
| zipf | 100000 | sequential | 1.428 | 1.034 | 0.94 |  |
| zipf | 100000 | parallel-1 | 1.807 | 0.941 | 0.75 | 1.00 |
| zipf | 100000 | parallel-2 | 1.340 | 0.101 | 1.00 | 1.35 |
| zipf | 100000 | parallel-4 | 1.310 | 0.156 | 1.03 | 1.38 |
| zipf | 100000 | parallel-8 | 1.340 | 0.131 | 1.00 | 1.35 |
| zipf | 100000 | parallel-12 | 1.574 | 0.913 | 0.86 | 1.15 |
| multimodal | 100000 | std | 1.179 | 0.088 | 1.00 |  |
| multimodal | 100000 | sequential | 1.131 | 0.099 | 1.04 |  |
| multimodal | 100000 | parallel-1 | 1.176 | 0.094 | 1.00 | 1.00 |
| multimodal | 100000 | parallel-2 | 1.174 | 0.135 | 1.00 | 1.00 |
| multimodal | 100000 | parallel-4 | 1.161 | 0.106 | 1.02 | 1.01 |
| multimodal | 100000 | parallel-8 | 1.176 | 0.196 | 1.00 | 1.00 |
| multimodal | 100000 | parallel-12 | 1.169 | 0.112 | 1.01 | 1.01 |
| duplicates | 100000 | std | 0.241 | 0.013 | 1.00 |  |
| duplicates | 100000 | sequential | 0.247 | 0.008 | 0.97 |  |
| duplicates | 100000 | parallel-1 | 0.250 | 0.020 | 0.96 | 1.00 |
| duplicates | 100000 | parallel-2 | 0.252 | 0.007 | 0.95 | 0.99 |
| duplicates | 100000 | parallel-4 | 0.250 | 0.005 | 0.96 | 1.00 |
| duplicates | 100000 | parallel-8 | 0.247 | 0.008 | 0.98 | 1.02 |
| duplicates | 100000 | parallel-12 | 0.246 | 0.010 | 0.98 | 1.02 |
| constant | 100000 | std | 0.068 | 0.003 | 1.00 |  |
| constant | 100000 | sequential | 0.072 | 0.013 | 0.95 |  |
| constant | 100000 | parallel-1 | 0.070 | 0.013 | 0.97 | 1.00 |
| constant | 100000 | parallel-2 | 0.075 | 0.012 | 0.91 | 0.94 |
| constant | 100000 | parallel-4 | 0.069 | 0.014 | 0.98 | 1.02 |
| constant | 100000 | parallel-8 | 0.080 | 0.018 | 0.85 | 0.88 |
| constant | 100000 | parallel-12 | 0.079 | 0.018 | 0.86 | 0.89 |
| clusters | 100000 | std | 0.709 | 0.019 | 1.00 |  |
| clusters | 100000 | sequential | 0.715 | 0.059 | 0.99 |  |
| clusters | 100000 | parallel-1 | 0.714 | 0.053 | 0.99 | 1.00 |
| clusters | 100000 | parallel-2 | 0.711 | 0.058 | 1.00 | 1.00 |
| clusters | 100000 | parallel-4 | 0.704 | 0.021 | 1.01 | 1.01 |
| clusters | 100000 | parallel-8 | 0.699 | 0.033 | 1.02 | 1.02 |
| clusters | 100000 | parallel-12 | 0.699 | 0.032 | 1.02 | 1.02 |
| sorted | 100000 | std | 0.066 | 0.009 | 1.00 |  |
| sorted | 100000 | sequential | 0.070 | 0.012 | 0.94 |  |
| sorted | 100000 | parallel-1 | 0.065 | 0.002 | 1.02 | 1.00 |
| sorted | 100000 | parallel-2 | 0.067 | 0.008 | 0.99 | 0.97 |
| sorted | 100000 | parallel-4 | 0.076 | 0.012 | 0.87 | 0.85 |
| sorted | 100000 | parallel-8 | 0.071 | 0.012 | 0.94 | 0.93 |
| sorted | 100000 | parallel-12 | 0.072 | 0.012 | 0.93 | 0.91 |
| reverse | 100000 | std | 0.097 | 0.016 | 1.00 |  |
| reverse | 100000 | sequential | 0.100 | 0.020 | 0.97 |  |
| reverse | 100000 | parallel-1 | 0.095 | 0.010 | 1.02 | 1.00 |
| reverse | 100000 | parallel-2 | 0.097 | 0.024 | 1.00 | 0.98 |
| reverse | 100000 | parallel-4 | 0.095 | 0.019 | 1.02 | 1.00 |
| reverse | 100000 | parallel-8 | 0.094 | 0.012 | 1.03 | 1.01 |
| reverse | 100000 | parallel-12 | 0.091 | 0.005 | 1.06 | 1.04 |
| uniform | 200000 | std | 3.371 | 0.335 | 1.00 |  |
| uniform | 200000 | sequential | 10.215 | 0.817 | 0.33 |  |
| uniform | 200000 | parallel-1 | 10.208 | 0.753 | 0.33 | 1.00 |
| uniform | 200000 | parallel-2 | 6.339 | 0.590 | 0.53 | 1.61 |
| uniform | 200000 | parallel-4 | 4.112 | 0.740 | 0.82 | 2.48 |
| uniform | 200000 | parallel-8 | 5.147 | 1.054 | 0.66 | 1.98 |
| uniform | 200000 | parallel-12 | 4.388 | 1.363 | 0.77 | 2.33 |
| log-uniform | 200000 | std | 3.453 | 0.280 | 1.00 |  |
| log-uniform | 200000 | sequential | 9.749 | 0.696 | 0.35 |  |
| log-uniform | 200000 | parallel-1 | 10.607 | 2.220 | 0.33 | 1.00 |
| log-uniform | 200000 | parallel-2 | 6.098 | 0.470 | 0.57 | 1.74 |
| log-uniform | 200000 | parallel-4 | 4.191 | 0.807 | 0.82 | 2.53 |
| log-uniform | 200000 | parallel-8 | 4.372 | 0.348 | 0.79 | 2.43 |
| log-uniform | 200000 | parallel-12 | 4.692 | 0.676 | 0.74 | 2.26 |
| normal | 200000 | std | 3.561 | 2.845 | 1.00 |  |
| normal | 200000 | sequential | 15.094 | 6.244 | 0.24 |  |
| normal | 200000 | parallel-1 | 12.662 | 0.986 | 0.28 | 1.00 |
| normal | 200000 | parallel-2 | 10.142 | 1.929 | 0.35 | 1.25 |
| normal | 200000 | parallel-4 | 6.441 | 1.828 | 0.55 | 1.97 |
| normal | 200000 | parallel-8 | 5.090 | 1.230 | 0.70 | 2.49 |
| normal | 200000 | parallel-12 | 5.007 | 0.474 | 0.71 | 2.53 |
| lognormal | 200000 | std | 3.923 | 2.199 | 1.00 |  |
| lognormal | 200000 | sequential | 14.387 | 8.694 | 0.27 |  |
| lognormal | 200000 | parallel-1 | 17.084 | 5.687 | 0.23 | 1.00 |
| lognormal | 200000 | parallel-2 | 6.933 | 0.902 | 0.57 | 2.46 |
| lognormal | 200000 | parallel-4 | 5.463 | 0.340 | 0.72 | 3.13 |
| lognormal | 200000 | parallel-8 | 4.524 | 0.298 | 0.87 | 3.78 |
| lognormal | 200000 | parallel-12 | 4.758 | 0.739 | 0.82 | 3.59 |
| exponential | 200000 | std | 3.591 | 0.164 | 1.00 |  |
| exponential | 200000 | sequential | 12.481 | 0.741 | 0.29 |  |
| exponential | 200000 | parallel-1 | 12.695 | 4.788 | 0.28 | 1.00 |
| exponential | 200000 | parallel-2 | 7.284 | 0.516 | 0.49 | 1.74 |
| exponential | 200000 | parallel-4 | 5.454 | 0.967 | 0.66 | 2.33 |
| exponential | 200000 | parallel-8 | 5.159 | 0.838 | 0.70 | 2.46 |
| exponential | 200000 | parallel-12 | 4.897 | 0.589 | 0.73 | 2.59 |
| pareto | 200000 | std | 0.871 | 0.098 | 1.00 |  |
| pareto | 200000 | sequential | 10.265 | 7.555 | 0.08 |  |
| pareto | 200000 | parallel-1 | 14.119 | 9.233 | 0.06 | 1.00 |
| pareto | 200000 | parallel-2 | 8.271 | 3.941 | 0.11 | 1.71 |
| pareto | 200000 | parallel-4 | 5.914 | 1.133 | 0.15 | 2.39 |
| pareto | 200000 | parallel-8 | 5.997 | 1.220 | 0.15 | 2.35 |
| pareto | 200000 | parallel-12 | 6.454 | 1.293 | 0.13 | 2.19 |
| zipf | 200000 | std | 2.627 | 0.092 | 1.00 |  |
| zipf | 200000 | sequential | 19.489 | 0.338 | 0.13 |  |
| zipf | 200000 | parallel-1 | 19.500 | 0.236 | 0.13 | 1.00 |
| zipf | 200000 | parallel-2 | 12.278 | 3.537 | 0.21 | 1.59 |
| zipf | 200000 | parallel-4 | 7.312 | 0.541 | 0.36 | 2.67 |
| zipf | 200000 | parallel-8 | 9.142 | 1.966 | 0.29 | 2.13 |
| zipf | 200000 | parallel-12 | 9.009 | 0.362 | 0.29 | 2.16 |
| multimodal | 200000 | std | 2.411 | 0.133 | 1.00 |  |
| multimodal | 200000 | sequential | 17.865 | 5.313 | 0.13 |  |
| multimodal | 200000 | parallel-1 | 17.945 | 3.679 | 0.13 | 1.00 |
| multimodal | 200000 | parallel-2 | 11.482 | 0.776 | 0.21 | 1.56 |
| multimodal | 200000 | parallel-4 | 7.337 | 0.729 | 0.33 | 2.45 |
| multimodal | 200000 | parallel-8 | 8.462 | 0.610 | 0.28 | 2.12 |
| multimodal | 200000 | parallel-12 | 8.462 | 0.510 | 0.28 | 2.12 |
| duplicates | 200000 | std | 1.028 | 0.497 | 1.00 |  |
| duplicates | 200000 | sequential | 14.522 | 1.016 | 0.07 |  |
| duplicates | 200000 | parallel-1 | 15.373 | 1.001 | 0.07 | 1.00 |
| duplicates | 200000 | parallel-2 | 10.509 | 2.351 | 0.10 | 1.46 |
| duplicates | 200000 | parallel-4 | 8.558 | 1.474 | 0.12 | 1.80 |
| duplicates | 200000 | parallel-8 | 8.516 | 1.974 | 0.12 | 1.81 |
| duplicates | 200000 | parallel-12 | 8.294 | 0.946 | 0.12 | 1.85 |
| constant | 200000 | std | 0.200 | 0.113 | 1.00 |  |
| constant | 200000 | sequential | 0.870 | 0.329 | 0.23 |  |
| constant | 200000 | parallel-1 | 0.773 | 0.177 | 0.26 | 1.00 |
| constant | 200000 | parallel-2 | 0.561 | 0.241 | 0.36 | 1.38 |
| constant | 200000 | parallel-4 | 0.439 | 0.084 | 0.46 | 1.76 |
| constant | 200000 | parallel-8 | 0.463 | 0.035 | 0.43 | 1.67 |
| constant | 200000 | parallel-12 | 0.544 | 0.244 | 0.37 | 1.42 |
| clusters | 200000 | std | 1.638 | 0.174 | 1.00 |  |
| clusters | 200000 | sequential | 19.033 | 0.626 | 0.09 |  |
| clusters | 200000 | parallel-1 | 19.337 | 2.612 | 0.08 | 1.00 |
| clusters | 200000 | parallel-2 | 12.253 | 1.317 | 0.13 | 1.58 |
| clusters | 200000 | parallel-4 | 8.941 | 0.348 | 0.18 | 2.16 |
| clusters | 200000 | parallel-8 | 8.385 | 0.525 | 0.20 | 2.31 |
| clusters | 200000 | parallel-12 | 8.400 | 0.298 | 0.20 | 2.30 |
| sorted | 200000 | std | 0.156 | 0.510 | 1.00 |  |
| sorted | 200000 | sequential | 9.983 | 3.455 | 0.02 |  |
| sorted | 200000 | parallel-1 | 9.609 | 0.780 | 0.02 | 1.00 |
| sorted | 200000 | parallel-2 | 6.246 | 0.556 | 0.03 | 1.54 |
| sorted | 200000 | parallel-4 | 4.330 | 1.614 | 0.04 | 2.22 |
| sorted | 200000 | parallel-8 | 4.716 | 0.596 | 0.03 | 2.04 |
| sorted | 200000 | parallel-12 | 4.443 | 0.543 | 0.04 | 2.16 |
| reverse | 200000 | std | 0.311 | 0.192 | 1.00 |  |
| reverse | 200000 | sequential | 9.169 | 1.225 | 0.03 |  |
| reverse | 200000 | parallel-1 | 9.422 | 0.446 | 0.03 | 1.00 |
| reverse | 200000 | parallel-2 | 6.430 | 1.569 | 0.05 | 1.47 |
| reverse | 200000 | parallel-4 | 4.090 | 0.815 | 0.08 | 2.30 |
| reverse | 200000 | parallel-8 | 4.548 | 0.475 | 0.07 | 2.07 |
| reverse | 200000 | parallel-12 | 4.326 | 0.399 | 0.07 | 2.18 |
| uniform | 300000 | std | 9.002 | 4.776 | 1.00 |  |
| uniform | 300000 | sequential | 26.402 | 3.247 | 0.34 |  |
| uniform | 300000 | parallel-1 | 25.082 | 1.664 | 0.36 | 1.00 |
| uniform | 300000 | parallel-2 | 14.673 | 5.093 | 0.61 | 1.71 |
| uniform | 300000 | parallel-4 | 9.377 | 0.876 | 0.96 | 2.67 |
| uniform | 300000 | parallel-8 | 7.934 | 0.752 | 1.13 | 3.16 |
| uniform | 300000 | parallel-12 | 8.193 | 2.906 | 1.10 | 3.06 |
| log-uniform | 300000 | std | 5.977 | 0.479 | 1.00 |  |
| log-uniform | 300000 | sequential | 24.032 | 3.261 | 0.25 |  |
| log-uniform | 300000 | parallel-1 | 24.108 | 2.091 | 0.25 | 1.00 |
| log-uniform | 300000 | parallel-2 | 14.120 | 3.213 | 0.42 | 1.71 |
| log-uniform | 300000 | parallel-4 | 9.092 | 1.739 | 0.66 | 2.65 |
| log-uniform | 300000 | parallel-8 | 8.025 | 0.349 | 0.74 | 3.00 |
| log-uniform | 300000 | parallel-12 | 7.447 | 0.867 | 0.80 | 3.24 |
| normal | 300000 | std | 5.444 | 0.239 | 1.00 |  |
| normal | 300000 | sequential | 22.949 | 2.258 | 0.24 |  |
| normal | 300000 | parallel-1 | 23.857 | 4.959 | 0.23 | 1.00 |
| normal | 300000 | parallel-2 | 12.158 | 0.703 | 0.45 | 1.96 |
| normal | 300000 | parallel-4 | 8.451 | 0.668 | 0.64 | 2.82 |
| normal | 300000 | parallel-8 | 7.108 | 1.310 | 0.77 | 3.36 |
| normal | 300000 | parallel-12 | 6.896 | 0.509 | 0.79 | 3.46 |
| lognormal | 300000 | std | 5.534 | 2.078 | 1.00 |  |
| lognormal | 300000 | sequential | 20.534 | 3.275 | 0.27 |  |
| lognormal | 300000 | parallel-1 | 19.723 | 2.598 | 0.28 | 1.00 |
| lognormal | 300000 | parallel-2 | 11.367 | 4.838 | 0.49 | 1.74 |
| lognormal | 300000 | parallel-4 | 7.428 | 0.533 | 0.75 | 2.66 |
| lognormal | 300000 | parallel-8 | 6.437 | 0.369 | 0.86 | 3.06 |
| lognormal | 300000 | parallel-12 | 6.903 | 2.036 | 0.80 | 2.86 |
| exponential | 300000 | std | 5.365 | 0.120 | 1.00 |  |
| exponential | 300000 | sequential | 21.074 | 1.012 | 0.25 |  |
| exponential | 300000 | parallel-1 | 21.253 | 0.451 | 0.25 | 1.00 |
| exponential | 300000 | parallel-2 | 16.997 | 4.770 | 0.32 | 1.25 |
| exponential | 300000 | parallel-4 | 8.136 | 2.074 | 0.66 | 2.61 |
| exponential | 300000 | parallel-8 | 6.971 | 0.219 | 0.77 | 3.05 |
| exponential | 300000 | parallel-12 | 6.808 | 0.318 | 0.79 | 3.12 |
| pareto | 300000 | std | 1.220 | 0.024 | 1.00 |  |
| pareto | 300000 | sequential | 15.199 | 4.467 | 0.08 |  |
| pareto | 300000 | parallel-1 | 15.450 | 0.357 | 0.08 | 1.00 |
| pareto | 300000 | parallel-2 | 9.143 | 0.244 | 0.13 | 1.69 |
| pareto | 300000 | parallel-4 | 6.323 | 0.388 | 0.19 | 2.44 |
| pareto | 300000 | parallel-8 | 6.484 | 0.551 | 0.19 | 2.38 |
| pareto | 300000 | parallel-12 | 6.549 | 0.335 | 0.19 | 2.36 |
| zipf | 300000 | std | 3.938 | 0.115 | 1.00 |  |
| zipf | 300000 | sequential | 28.694 | 4.346 | 0.14 |  |
| zipf | 300000 | parallel-1 | 29.604 | 1.349 | 0.13 | 1.00 |
| zipf | 300000 | parallel-2 | 16.462 | 1.073 | 0.24 | 1.80 |
| zipf | 300000 | parallel-4 | 10.799 | 2.011 | 0.36 | 2.74 |
| zipf | 300000 | parallel-8 | 9.965 | 0.436 | 0.40 | 2.97 |
| zipf | 300000 | parallel-12 | 9.632 | 0.485 | 0.41 | 3.07 |
| multimodal | 300000 | std | 3.694 | 0.185 | 1.00 |  |
| multimodal | 300000 | sequential | 26.284 | 0.951 | 0.14 |  |
| multimodal | 300000 | parallel-1 | 27.977 | 2.733 | 0.13 | 1.00 |
| multimodal | 300000 | parallel-2 | 17.006 | 4.124 | 0.22 | 1.65 |
| multimodal | 300000 | parallel-4 | 10.306 | 0.691 | 0.36 | 2.71 |
| multimodal | 300000 | parallel-8 | 8.947 | 0.717 | 0.41 | 3.13 |
| multimodal | 300000 | parallel-12 | 9.240 | 1.236 | 0.40 | 3.03 |
| duplicates | 300000 | std | 0.877 | 0.206 | 1.00 |  |
| duplicates | 300000 | sequential | 20.862 | 1.499 | 0.04 |  |
| duplicates | 300000 | parallel-1 | 20.440 | 3.144 | 0.04 | 1.00 |
| duplicates | 300000 | parallel-2 | 12.230 | 0.876 | 0.07 | 1.67 |
| duplicates | 300000 | parallel-4 | 9.554 | 0.880 | 0.09 | 2.14 |
| duplicates | 300000 | parallel-8 | 8.434 | 1.028 | 0.10 | 2.42 |
| duplicates | 300000 | parallel-12 | 8.840 | 1.473 | 0.10 | 2.31 |
| constant | 300000 | std | 0.214 | 0.086 | 1.00 |  |
| constant | 300000 | sequential | 0.888 | 0.046 | 0.24 |  |
| constant | 300000 | parallel-1 | 0.970 | 0.049 | 0.22 | 1.00 |
| constant | 300000 | parallel-2 | 0.602 | 0.016 | 0.36 | 1.61 |
| constant | 300000 | parallel-4 | 0.424 | 0.037 | 0.50 | 2.29 |
| constant | 300000 | parallel-8 | 0.440 | 0.035 | 0.49 | 2.20 |
| constant | 300000 | parallel-12 | 0.429 | 0.045 | 0.50 | 2.26 |
| clusters | 300000 | std | 2.390 | 0.080 | 1.00 |  |
| clusters | 300000 | sequential | 27.151 | 0.619 | 0.09 |  |
| clusters | 300000 | parallel-1 | 27.455 | 1.675 | 0.09 | 1.00 |
| clusters | 300000 | parallel-2 | 16.012 | 0.646 | 0.15 | 1.71 |
| clusters | 300000 | parallel-4 | 10.305 | 1.203 | 0.23 | 2.66 |
| clusters | 300000 | parallel-8 | 9.305 | 1.283 | 0.26 | 2.95 |
| clusters | 300000 | parallel-12 | 9.359 | 0.191 | 0.26 | 2.93 |
| sorted | 300000 | std | 0.230 | 0.046 | 1.00 |  |
| sorted | 300000 | sequential | 18.958 | 0.582 | 0.01 |  |
| sorted | 300000 | parallel-1 | 18.771 | 1.638 | 0.01 | 1.00 |
| sorted | 300000 | parallel-2 | 11.005 | 4.006 | 0.02 | 1.71 |
| sorted | 300000 | parallel-4 | 7.880 | 2.000 | 0.03 | 2.38 |
| sorted | 300000 | parallel-8 | 6.799 | 0.294 | 0.03 | 2.76 |
| sorted | 300000 | parallel-12 | 6.684 | 0.375 | 0.03 | 2.81 |
| reverse | 300000 | std | 0.375 | 0.045 | 1.00 |  |
| reverse | 300000 | sequential | 18.450 | 0.264 | 0.02 |  |
| reverse | 300000 | parallel-1 | 19.168 | 4.496 | 0.02 | 1.00 |
| reverse | 300000 | parallel-2 | 10.627 | 0.219 | 0.04 | 1.80 |
| reverse | 300000 | parallel-4 | 7.224 | 0.442 | 0.05 | 2.65 |
| reverse | 300000 | parallel-8 | 6.635 | 0.121 | 0.06 | 2.89 |
| reverse | 300000 | parallel-12 | 6.533 | 0.253 | 0.06 | 2.93 |
| uniform | 500000 | std | 9.663 | 3.249 | 1.00 |  |
| uniform | 500000 | sequential | 34.349 | 0.680 | 0.28 |  |
| uniform | 500000 | parallel-1 | 34.622 | 1.481 | 0.28 | 1.00 |
| uniform | 500000 | parallel-2 | 18.938 | 1.098 | 0.51 | 1.83 |
| uniform | 500000 | parallel-4 | 13.234 | 0.599 | 0.73 | 2.62 |
| uniform | 500000 | parallel-8 | 9.352 | 1.215 | 1.03 | 3.70 |
| uniform | 500000 | parallel-12 | 8.649 | 1.342 | 1.12 | 4.00 |
| log-uniform | 500000 | std | 9.772 | 0.196 | 1.00 |  |
| log-uniform | 500000 | sequential | 36.765 | 3.862 | 0.27 |  |
| log-uniform | 500000 | parallel-1 | 37.873 | 4.478 | 0.26 | 1.00 |
| log-uniform | 500000 | parallel-2 | 19.643 | 4.564 | 0.50 | 1.93 |
| log-uniform | 500000 | parallel-4 | 11.952 | 1.818 | 0.82 | 3.17 |
| log-uniform | 500000 | parallel-8 | 9.672 | 1.335 | 1.01 | 3.92 |
| log-uniform | 500000 | parallel-12 | 9.763 | 0.866 | 1.00 | 3.88 |
| normal | 500000 | std | 10.504 | 6.437 | 1.00 |  |
| normal | 500000 | sequential | 36.296 | 2.152 | 0.29 |  |
| normal | 500000 | parallel-1 | 37.959 | 3.728 | 0.28 | 1.00 |
| normal | 500000 | parallel-2 | 19.123 | 3.037 | 0.55 | 1.98 |
| normal | 500000 | parallel-4 | 12.975 | 1.883 | 0.81 | 2.93 |
| normal | 500000 | parallel-8 | 8.856 | 1.007 | 1.19 | 4.29 |
| normal | 500000 | parallel-12 | 9.258 | 2.080 | 1.13 | 4.10 |
| lognormal | 500000 | std | 11.901 | 2.548 | 1.00 |  |
| lognormal | 500000 | sequential | 42.716 | 8.806 | 0.28 |  |
| lognormal | 500000 | parallel-1 | 39.746 | 6.923 | 0.30 | 1.00 |
| lognormal | 500000 | parallel-2 | 23.766 | 8.082 | 0.50 | 1.67 |
| lognormal | 500000 | parallel-4 | 14.974 | 2.337 | 0.79 | 2.65 |
| lognormal | 500000 | parallel-8 | 9.824 | 0.765 | 1.21 | 4.05 |
| lognormal | 500000 | parallel-12 | 9.987 | 1.370 | 1.19 | 3.98 |
| exponential | 500000 | std | 12.200 | 3.751 | 1.00 |  |
| exponential | 500000 | sequential | 40.982 | 8.887 | 0.30 |  |
| exponential | 500000 | parallel-1 | 37.494 | 5.549 | 0.33 | 1.00 |
| exponential | 500000 | parallel-2 | 19.647 | 1.894 | 0.62 | 1.91 |
| exponential | 500000 | parallel-4 | 14.231 | 1.709 | 0.86 | 2.63 |
| exponential | 500000 | parallel-8 | 8.893 | 0.612 | 1.37 | 4.22 |
| exponential | 500000 | parallel-12 | 9.418 | 0.958 | 1.30 | 3.98 |
| pareto | 500000 | std | 2.866 | 1.356 | 1.00 |  |
| pareto | 500000 | sequential | 31.194 | 4.884 | 0.09 |  |
| pareto | 500000 | parallel-1 | 30.056 | 0.860 | 0.10 | 1.00 |
| pareto | 500000 | parallel-2 | 16.215 | 5.358 | 0.18 | 1.85 |
| pareto | 500000 | parallel-4 | 12.155 | 3.555 | 0.24 | 2.47 |
| pareto | 500000 | parallel-8 | 8.222 | 1.751 | 0.35 | 3.66 |
| pareto | 500000 | parallel-12 | 9.129 | 1.643 | 0.31 | 3.29 |
| zipf | 500000 | std | 8.421 | 4.221 | 1.00 |  |
| zipf | 500000 | sequential | 53.450 | 7.114 | 0.16 |  |
| zipf | 500000 | parallel-1 | 54.768 | 6.820 | 0.15 | 1.00 |
| zipf | 500000 | parallel-2 | 28.155 | 2.414 | 0.30 | 1.95 |
| zipf | 500000 | parallel-4 | 19.573 | 1.731 | 0.43 | 2.80 |
| zipf | 500000 | parallel-8 | 11.903 | 3.346 | 0.71 | 4.60 |
| zipf | 500000 | parallel-12 | 12.333 | 2.733 | 0.68 | 4.44 |
| multimodal | 500000 | std | 9.373 | 3.365 | 1.00 |  |
| multimodal | 500000 | sequential | 48.312 | 3.002 | 0.19 |  |
| multimodal | 500000 | parallel-1 | 52.886 | 8.469 | 0.18 | 1.00 |
| multimodal | 500000 | parallel-2 | 29.047 | 3.727 | 0.32 | 1.82 |
| multimodal | 500000 | parallel-4 | 18.722 | 2.094 | 0.50 | 2.82 |
| multimodal | 500000 | parallel-8 | 10.952 | 0.932 | 0.86 | 4.83 |
| multimodal | 500000 | parallel-12 | 12.378 | 1.845 | 0.76 | 4.27 |
| duplicates | 500000 | std | 1.886 | 0.882 | 1.00 |  |
| duplicates | 500000 | sequential | 36.244 | 3.736 | 0.05 |  |
| duplicates | 500000 | parallel-1 | 37.154 | 5.886 | 0.05 | 1.00 |
| duplicates | 500000 | parallel-2 | 21.113 | 3.108 | 0.09 | 1.76 |
| duplicates | 500000 | parallel-4 | 15.286 | 1.377 | 0.12 | 2.43 |
| duplicates | 500000 | parallel-8 | 10.082 | 0.797 | 0.19 | 3.69 |
| duplicates | 500000 | parallel-12 | 11.216 | 3.491 | 0.17 | 3.31 |
| constant | 500000 | std | 0.561 | 0.233 | 1.00 |  |
| constant | 500000 | sequential | 1.988 | 0.846 | 0.28 |  |
| constant | 500000 | parallel-1 | 1.739 | 0.191 | 0.32 | 1.00 |
| constant | 500000 | parallel-2 | 1.003 | 0.272 | 0.56 | 1.73 |
| constant | 500000 | parallel-4 | 1.018 | 0.379 | 0.55 | 1.71 |
| constant | 500000 | parallel-8 | 0.628 | 0.159 | 0.89 | 2.77 |
| constant | 500000 | parallel-12 | 0.532 | 0.102 | 1.05 | 3.27 |
| clusters | 500000 | std | 4.691 | 0.609 | 1.00 |  |
| clusters | 500000 | sequential | 48.467 | 4.820 | 0.10 |  |
| clusters | 500000 | parallel-1 | 53.745 | 8.271 | 0.09 | 1.00 |
| clusters | 500000 | parallel-2 | 28.057 | 2.983 | 0.17 | 1.92 |
| clusters | 500000 | parallel-4 | 19.211 | 2.925 | 0.24 | 2.80 |
| clusters | 500000 | parallel-8 | 11.002 | 4.507 | 0.43 | 4.89 |
| clusters | 500000 | parallel-12 | 11.774 | 1.552 | 0.40 | 4.56 |
| sorted | 500000 | std | 0.386 | 0.499 | 1.00 |  |
| sorted | 500000 | sequential | 31.197 | 5.321 | 0.01 |  |
| sorted | 500000 | parallel-1 | 32.461 | 6.681 | 0.01 | 1.00 |
| sorted | 500000 | parallel-2 | 16.493 | 0.800 | 0.02 | 1.97 |
| sorted | 500000 | parallel-4 | 12.881 | 1.292 | 0.03 | 2.52 |
| sorted | 500000 | parallel-8 | 7.799 | 1.808 | 0.05 | 4.16 |
| sorted | 500000 | parallel-12 | 8.106 | 1.528 | 0.05 | 4.00 |
| reverse | 500000 | std | 1.319 | 1.334 | 1.00 |  |
| reverse | 500000 | sequential | 35.024 | 8.950 | 0.04 |  |
| reverse | 500000 | parallel-1 | 32.361 | 6.909 | 0.04 | 1.00 |
| reverse | 500000 | parallel-2 | 19.110 | 3.418 | 0.07 | 1.69 |
| reverse | 500000 | parallel-4 | 12.261 | 1.390 | 0.11 | 2.64 |
| reverse | 500000 | parallel-8 | 8.527 | 0.959 | 0.15 | 3.80 |
| reverse | 500000 | parallel-12 | 7.589 | 1.037 | 0.17 | 4.26 |
| uniform | 700000 | std | 17.865 | 4.791 | 1.00 |  |
| uniform | 700000 | sequential | 53.696 | 4.364 | 0.33 |  |
| uniform | 700000 | parallel-1 | 52.008 | 7.291 | 0.34 | 1.00 |
| uniform | 700000 | parallel-2 | 27.167 | 1.069 | 0.66 | 1.91 |
| uniform | 700000 | parallel-4 | 16.171 | 2.235 | 1.10 | 3.22 |
| uniform | 700000 | parallel-8 | 14.021 | 0.589 | 1.27 | 3.71 |
| uniform | 700000 | parallel-12 | 12.354 | 1.657 | 1.45 | 4.21 |
| log-uniform | 700000 | std | 16.526 | 6.164 | 1.00 |  |
| log-uniform | 700000 | sequential | 55.541 | 3.553 | 0.30 |  |
| log-uniform | 700000 | parallel-1 | 49.878 | 5.944 | 0.33 | 1.00 |
| log-uniform | 700000 | parallel-2 | 29.089 | 5.612 | 0.57 | 1.71 |
| log-uniform | 700000 | parallel-4 | 18.141 | 2.423 | 0.91 | 2.75 |
| log-uniform | 700000 | parallel-8 | 13.814 | 2.339 | 1.20 | 3.61 |
| log-uniform | 700000 | parallel-12 | 13.069 | 3.071 | 1.26 | 3.82 |
| normal | 700000 | std | 16.153 | 2.947 | 1.00 |  |
| normal | 700000 | sequential | 56.983 | 8.359 | 0.28 |  |
| normal | 700000 | parallel-1 | 53.133 | 3.761 | 0.30 | 1.00 |
| normal | 700000 | parallel-2 | 28.750 | 6.196 | 0.56 | 1.85 |
| normal | 700000 | parallel-4 | 18.323 | 3.654 | 0.88 | 2.90 |
| normal | 700000 | parallel-8 | 14.559 | 2.961 | 1.11 | 3.65 |
| normal | 700000 | parallel-12 | 12.270 | 2.410 | 1.32 | 4.33 |
| lognormal | 700000 | std | 16.440 | 8.744 | 1.00 |  |
| lognormal | 700000 | sequential | 56.126 | 3.838 | 0.29 |  |
| lognormal | 700000 | parallel-1 | 52.909 | 6.231 | 0.31 | 1.00 |
| lognormal | 700000 | parallel-2 | 27.725 | 2.410 | 0.59 | 1.91 |
| lognormal | 700000 | parallel-4 | 15.863 | 2.098 | 1.04 | 3.34 |
| lognormal | 700000 | parallel-8 | 13.753 | 1.266 | 1.20 | 3.85 |
| lognormal | 700000 | parallel-12 | 12.447 | 3.003 | 1.32 | 4.25 |
| exponential | 700000 | std | 16.655 | 5.005 | 1.00 |  |
| exponential | 700000 | sequential | 51.487 | 9.768 | 0.32 |  |
| exponential | 700000 | parallel-1 | 53.925 | 6.848 | 0.31 | 1.00 |
| exponential | 700000 | parallel-2 | 29.184 | 3.962 | 0.57 | 1.85 |
| exponential | 700000 | parallel-4 | 20.739 | 3.289 | 0.80 | 2.60 |
| exponential | 700000 | parallel-8 | 13.646 | 2.322 | 1.22 | 3.95 |
| exponential | 700000 | parallel-12 | 12.364 | 1.845 | 1.35 | 4.36 |
| pareto | 700000 | std | 5.984 | 3.859 | 1.00 |  |
| pareto | 700000 | sequential | 40.650 | 6.423 | 0.15 |  |
| pareto | 700000 | parallel-1 | 42.990 | 9.227 | 0.14 | 1.00 |
| pareto | 700000 | parallel-2 | 25.029 | 4.602 | 0.24 | 1.72 |
| pareto | 700000 | parallel-4 | 16.387 | 1.196 | 0.37 | 2.62 |
| pareto | 700000 | parallel-8 | 14.057 | 2.847 | 0.43 | 3.06 |
| pareto | 700000 | parallel-12 | 13.059 | 1.236 | 0.46 | 3.29 |
| zipf | 700000 | std | 12.231 | 1.406 | 1.00 |  |
| zipf | 700000 | sequential | 75.598 | 2.865 | 0.16 |  |
| zipf | 700000 | parallel-1 | 70.506 | 5.679 | 0.17 | 1.00 |
| zipf | 700000 | parallel-2 | 40.127 | 5.732 | 0.30 | 1.76 |
| zipf | 700000 | parallel-4 | 27.099 | 3.349 | 0.45 | 2.60 |
| zipf | 700000 | parallel-8 | 18.736 | 0.623 | 0.65 | 3.76 |
| zipf | 700000 | parallel-12 | 18.443 | 7.494 | 0.66 | 3.82 |
| multimodal | 700000 | std | 9.643 | 1.729 | 1.00 |  |
| multimodal | 700000 | sequential | 72.319 | 11.618 | 0.13 |  |
| multimodal | 700000 | parallel-1 | 72.192 | 4.933 | 0.13 | 1.00 |
| multimodal | 700000 | parallel-2 | 43.187 | 5.038 | 0.22 | 1.67 |
| multimodal | 700000 | parallel-4 | 24.692 | 3.508 | 0.39 | 2.92 |
| multimodal | 700000 | parallel-8 | 18.792 | 1.516 | 0.51 | 3.84 |
| multimodal | 700000 | parallel-12 | 16.929 | 1.384 | 0.57 | 4.26 |
| duplicates | 700000 | std | 2.585 | 2.939 | 1.00 |  |
| duplicates | 700000 | sequential | 56.402 | 4.888 | 0.05 |  |
| duplicates | 700000 | parallel-1 | 55.156 | 7.116 | 0.05 | 1.00 |
| duplicates | 700000 | parallel-2 | 31.797 | 6.043 | 0.08 | 1.73 |
| duplicates | 700000 | parallel-4 | 21.859 | 3.328 | 0.12 | 2.52 |
| duplicates | 700000 | parallel-8 | 16.942 | 5.560 | 0.15 | 3.26 |
| duplicates | 700000 | parallel-12 | 14.380 | 2.332 | 0.18 | 3.84 |
| constant | 700000 | std | 0.790 | 0.800 | 1.00 |  |
| constant | 700000 | sequential | 2.489 | 0.973 | 0.32 |  |
| constant | 700000 | parallel-1 | 2.770 | 0.315 | 0.29 | 1.00 |
| constant | 700000 | parallel-2 | 1.873 | 0.819 | 0.42 | 1.48 |
| constant | 700000 | parallel-4 | 1.070 | 0.361 | 0.74 | 2.59 |
| constant | 700000 | parallel-8 | 0.943 | 0.082 | 0.84 | 2.94 |
| constant | 700000 | parallel-12 | 0.875 | 0.064 | 0.90 | 3.17 |
| clusters | 700000 | std | 8.034 | 2.502 | 1.00 |  |
| clusters | 700000 | sequential | 68.686 | 2.651 | 0.12 |  |
| clusters | 700000 | parallel-1 | 69.854 | 2.314 | 0.12 | 1.00 |
| clusters | 700000 | parallel-2 | 41.397 | 8.135 | 0.19 | 1.69 |
| clusters | 700000 | parallel-4 | 23.386 | 1.933 | 0.34 | 2.99 |
| clusters | 700000 | parallel-8 | 17.435 | 1.205 | 0.46 | 4.01 |
| clusters | 700000 | parallel-12 | 17.441 | 3.112 | 0.46 | 4.01 |
| sorted | 700000 | std | 1.060 | 0.850 | 1.00 |  |
| sorted | 700000 | sequential | 39.850 | 4.758 | 0.03 |  |
| sorted | 700000 | parallel-1 | 45.472 | 6.668 | 0.02 | 1.00 |
| sorted | 700000 | parallel-2 | 22.441 | 5.111 | 0.05 | 2.03 |
| sorted | 700000 | parallel-4 | 14.961 | 0.959 | 0.07 | 3.04 |
| sorted | 700000 | parallel-8 | 11.597 | 2.124 | 0.09 | 3.92 |
| sorted | 700000 | parallel-12 | 12.312 | 2.231 | 0.09 | 3.69 |
| reverse | 700000 | std | 1.707 | 1.488 | 1.00 |  |
| reverse | 700000 | sequential | 45.331 | 5.485 | 0.04 |  |
| reverse | 700000 | parallel-1 | 45.281 | 5.045 | 0.04 | 1.00 |
| reverse | 700000 | parallel-2 | 29.992 | 6.362 | 0.06 | 1.51 |
| reverse | 700000 | parallel-4 | 15.002 | 1.706 | 0.11 | 3.02 |
| reverse | 700000 | parallel-8 | 11.808 | 0.503 | 0.14 | 3.83 |
| reverse | 700000 | parallel-12 | 11.644 | 0.831 | 0.15 | 3.89 |
| uniform | 1000000 | std | 20.894 | 3.662 | 1.00 |  |
| uniform | 1000000 | sequential | 69.402 | 6.465 | 0.30 |  |
| uniform | 1000000 | parallel-1 | 70.907 | 7.162 | 0.29 | 1.00 |
| uniform | 1000000 | parallel-2 | 34.760 | 2.690 | 0.60 | 2.04 |
| uniform | 1000000 | parallel-4 | 26.034 | 5.145 | 0.80 | 2.72 |
| uniform | 1000000 | parallel-8 | 16.269 | 1.254 | 1.28 | 4.36 |
| uniform | 1000000 | parallel-12 | 15.000 | 0.344 | 1.39 | 4.73 |
| log-uniform | 1000000 | std | 21.408 | 2.089 | 1.00 |  |
| log-uniform | 1000000 | sequential | 66.647 | 6.012 | 0.32 |  |
| log-uniform | 1000000 | parallel-1 | 68.172 | 7.035 | 0.31 | 1.00 |
| log-uniform | 1000000 | parallel-2 | 34.201 | 2.709 | 0.63 | 1.99 |
| log-uniform | 1000000 | parallel-4 | 23.415 | 3.372 | 0.91 | 2.91 |
| log-uniform | 1000000 | parallel-8 | 16.931 | 7.330 | 1.26 | 4.03 |
| log-uniform | 1000000 | parallel-12 | 15.059 | 0.687 | 1.42 | 4.53 |
| normal | 1000000 | std | 21.043 | 7.683 | 1.00 |  |
| normal | 1000000 | sequential | 70.496 | 5.370 | 0.30 |  |
| normal | 1000000 | parallel-1 | 72.777 | 3.090 | 0.29 | 1.00 |
| normal | 1000000 | parallel-2 | 37.641 | 4.047 | 0.56 | 1.93 |
| normal | 1000000 | parallel-4 | 28.649 | 4.844 | 0.73 | 2.54 |
| normal | 1000000 | parallel-8 | 16.916 | 1.686 | 1.24 | 4.30 |
| normal | 1000000 | parallel-12 | 16.442 | 0.601 | 1.28 | 4.43 |
| lognormal | 1000000 | std | 19.136 | 1.494 | 1.00 |  |
| lognormal | 1000000 | sequential | 70.585 | 2.867 | 0.27 |  |
| lognormal | 1000000 | parallel-1 | 71.149 | 5.388 | 0.27 | 1.00 |
| lognormal | 1000000 | parallel-2 | 39.127 | 5.014 | 0.49 | 1.82 |
| lognormal | 1000000 | parallel-4 | 22.706 | 5.602 | 0.84 | 3.13 |
| lognormal | 1000000 | parallel-8 | 17.020 | 0.992 | 1.12 | 4.18 |
| lognormal | 1000000 | parallel-12 | 17.439 | 1.672 | 1.10 | 4.08 |
| exponential | 1000000 | std | 21.404 | 1.119 | 1.00 |  |
| exponential | 1000000 | sequential | 70.930 | 6.309 | 0.30 |  |
| exponential | 1000000 | parallel-1 | 71.144 | 5.244 | 0.30 | 1.00 |
| exponential | 1000000 | parallel-2 | 35.856 | 2.340 | 0.60 | 1.98 |
| exponential | 1000000 | parallel-4 | 29.430 | 4.006 | 0.73 | 2.42 |
| exponential | 1000000 | parallel-8 | 18.389 | 2.421 | 1.16 | 3.87 |
| exponential | 1000000 | parallel-12 | 17.975 | 6.107 | 1.19 | 3.96 |
| pareto | 1000000 | std | 4.974 | 1.039 | 1.00 |  |
| pareto | 1000000 | sequential | 54.912 | 5.337 | 0.09 |  |
| pareto | 1000000 | parallel-1 | 53.815 | 1.188 | 0.09 | 1.00 |
| pareto | 1000000 | parallel-2 | 30.220 | 5.666 | 0.16 | 1.78 |
| pareto | 1000000 | parallel-4 | 18.939 | 8.776 | 0.26 | 2.84 |
| pareto | 1000000 | parallel-8 | 15.444 | 2.817 | 0.32 | 3.48 |
| pareto | 1000000 | parallel-12 | 15.274 | 1.287 | 0.33 | 3.52 |
| zipf | 1000000 | std | 14.186 | 5.697 | 1.00 |  |
| zipf | 1000000 | sequential | 97.252 | 3.556 | 0.15 |  |
| zipf | 1000000 | parallel-1 | 97.262 | 2.379 | 0.15 | 1.00 |
| zipf | 1000000 | parallel-2 | 50.125 | 5.296 | 0.28 | 1.94 |
| zipf | 1000000 | parallel-4 | 27.875 | 2.727 | 0.51 | 3.49 |
| zipf | 1000000 | parallel-8 | 22.150 | 0.675 | 0.64 | 4.39 |
| zipf | 1000000 | parallel-12 | 23.756 | 3.306 | 0.60 | 4.09 |
| multimodal | 1000000 | std | 14.276 | 1.690 | 1.00 |  |
| multimodal | 1000000 | sequential | 107.537 | 2.993 | 0.13 |  |
| multimodal | 1000000 | parallel-1 | 108.402 | 3.741 | 0.13 | 1.00 |
| multimodal | 1000000 | parallel-2 | 57.164 | 2.543 | 0.25 | 1.90 |
| multimodal | 1000000 | parallel-4 | 36.588 | 4.771 | 0.39 | 2.96 |
| multimodal | 1000000 | parallel-8 | 24.069 | 1.431 | 0.59 | 4.50 |
| multimodal | 1000000 | parallel-12 | 23.654 | 0.220 | 0.60 | 4.58 |
| duplicates | 1000000 | std | 3.310 | 0.639 | 1.00 |  |
| duplicates | 1000000 | sequential | 71.807 | 6.519 | 0.05 |  |
| duplicates | 1000000 | parallel-1 | 73.243 | 10.325 | 0.05 | 1.00 |
| duplicates | 1000000 | parallel-2 | 43.100 | 4.490 | 0.08 | 1.70 |
| duplicates | 1000000 | parallel-4 | 24.398 | 2.976 | 0.14 | 3.00 |
| duplicates | 1000000 | parallel-8 | 17.668 | 1.705 | 0.19 | 4.15 |
| duplicates | 1000000 | parallel-12 | 18.515 | 1.324 | 0.18 | 3.96 |
| constant | 1000000 | std | 0.934 | 1.076 | 1.00 |  |
| constant | 1000000 | sequential | 3.169 | 1.521 | 0.29 |  |
| constant | 1000000 | parallel-1 | 3.261 | 0.402 | 0.29 | 1.00 |
| constant | 1000000 | parallel-2 | 1.769 | 0.256 | 0.53 | 1.84 |
| constant | 1000000 | parallel-4 | 1.312 | 0.046 | 0.71 | 2.49 |
| constant | 1000000 | parallel-8 | 0.967 | 0.296 | 0.97 | 3.37 |
| constant | 1000000 | parallel-12 | 1.044 | 0.203 | 0.89 | 3.12 |
| clusters | 1000000 | std | 12.273 | 4.728 | 1.00 |  |
| clusters | 1000000 | sequential | 99.595 | 5.922 | 0.12 |  |
| clusters | 1000000 | parallel-1 | 97.149 | 7.053 | 0.13 | 1.00 |
| clusters | 1000000 | parallel-2 | 51.327 | 5.620 | 0.24 | 1.89 |
| clusters | 1000000 | parallel-4 | 29.820 | 5.472 | 0.41 | 3.26 |
| clusters | 1000000 | parallel-8 | 22.330 | 2.784 | 0.55 | 4.35 |
| clusters | 1000000 | parallel-12 | 21.198 | 1.151 | 0.58 | 4.58 |
| sorted | 1000000 | std | 0.748 | 0.160 | 1.00 |  |
| sorted | 1000000 | sequential | 53.753 | 1.746 | 0.01 |  |
| sorted | 1000000 | parallel-1 | 55.105 | 7.753 | 0.01 | 1.00 |
| sorted | 1000000 | parallel-2 | 28.809 | 4.016 | 0.03 | 1.91 |
| sorted | 1000000 | parallel-4 | 17.627 | 2.477 | 0.04 | 3.13 |
| sorted | 1000000 | parallel-8 | 13.401 | 0.946 | 0.06 | 4.11 |
| sorted | 1000000 | parallel-12 | 13.273 | 1.176 | 0.06 | 4.15 |
| reverse | 1000000 | std | 1.767 | 0.423 | 1.00 |  |
| reverse | 1000000 | sequential | 53.839 | 5.907 | 0.03 |  |
| reverse | 1000000 | parallel-1 | 55.072 | 3.090 | 0.03 | 1.00 |
| reverse | 1000000 | parallel-2 | 30.390 | 2.401 | 0.06 | 1.81 |
| reverse | 1000000 | parallel-4 | 22.992 | 7.925 | 0.08 | 2.40 |
| reverse | 1000000 | parallel-8 | 13.261 | 0.466 | 0.13 | 4.15 |
| reverse | 1000000 | parallel-12 | 13.305 | 1.069 | 0.13 | 4.14 |
