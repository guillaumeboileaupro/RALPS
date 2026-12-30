| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over 1 worker |
|---|---:|---|---:|---:|---:|---:|
| uniform | 1000000 | std | 20.184 | 0.898 | 1.00 |  |
| uniform | 1000000 | sequential | 64.483 | 4.654 | 0.31 |  |
| uniform | 1000000 | parallel-1 | 65.519 | 2.498 | 0.31 | 1.00 |
| uniform | 1000000 | parallel-2 | 34.536 | 3.413 | 0.58 | 1.90 |
| uniform | 1000000 | parallel-4 | 18.674 | 1.822 | 1.08 | 3.51 |
| uniform | 1000000 | parallel-8 | 15.579 | 2.616 | 1.30 | 4.21 |
| uniform | 1000000 | parallel-12 | 14.239 | 1.645 | 1.42 | 4.60 |
| log-uniform | 1000000 | std | 20.199 | 2.968 | 1.00 |  |
| log-uniform | 1000000 | sequential | 64.096 | 3.818 | 0.32 |  |
| log-uniform | 1000000 | parallel-1 | 64.253 | 4.960 | 0.31 | 1.00 |
| log-uniform | 1000000 | parallel-2 | 33.654 | 1.393 | 0.60 | 1.91 |
| log-uniform | 1000000 | parallel-4 | 18.553 | 1.373 | 1.09 | 3.46 |
| log-uniform | 1000000 | parallel-8 | 15.708 | 4.293 | 1.29 | 4.09 |
| log-uniform | 1000000 | parallel-12 | 14.114 | 1.069 | 1.43 | 4.55 |
| normal | 1000000 | std | 19.996 | 0.961 | 1.00 |  |
| normal | 1000000 | sequential | 65.091 | 4.215 | 0.31 |  |
| normal | 1000000 | parallel-1 | 64.945 | 1.812 | 0.31 | 1.00 |
| normal | 1000000 | parallel-2 | 32.894 | 1.024 | 0.61 | 1.97 |
| normal | 1000000 | parallel-4 | 18.247 | 1.709 | 1.10 | 3.56 |
| normal | 1000000 | parallel-8 | 14.143 | 0.790 | 1.41 | 4.59 |
| normal | 1000000 | parallel-12 | 13.290 | 2.983 | 1.50 | 4.89 |
| lognormal | 1000000 | std | 18.414 | 3.364 | 1.00 |  |
| lognormal | 1000000 | sequential | 64.042 | 2.611 | 0.29 |  |
| lognormal | 1000000 | parallel-1 | 64.522 | 3.217 | 0.29 | 1.00 |
| lognormal | 1000000 | parallel-2 | 34.073 | 4.064 | 0.54 | 1.89 |
| lognormal | 1000000 | parallel-4 | 19.113 | 0.819 | 0.96 | 3.38 |
| lognormal | 1000000 | parallel-8 | 14.589 | 2.728 | 1.26 | 4.42 |
| lognormal | 1000000 | parallel-12 | 13.445 | 0.857 | 1.37 | 4.80 |
| exponential | 1000000 | std | 20.172 | 0.778 | 1.00 |  |
| exponential | 1000000 | sequential | 64.339 | 5.801 | 0.31 |  |
| exponential | 1000000 | parallel-1 | 65.285 | 5.135 | 0.31 | 1.00 |
| exponential | 1000000 | parallel-2 | 34.655 | 2.142 | 0.58 | 1.88 |
| exponential | 1000000 | parallel-4 | 19.977 | 3.137 | 1.01 | 3.27 |
| exponential | 1000000 | parallel-8 | 14.056 | 0.934 | 1.44 | 4.64 |
| exponential | 1000000 | parallel-12 | 13.747 | 1.068 | 1.47 | 4.75 |
| pareto | 1000000 | std | 4.588 | 0.300 | 1.00 |  |
| pareto | 1000000 | sequential | 52.670 | 3.445 | 0.09 |  |
| pareto | 1000000 | parallel-1 | 56.345 | 4.295 | 0.08 | 1.00 |
| pareto | 1000000 | parallel-2 | 30.030 | 5.048 | 0.15 | 1.88 |
| pareto | 1000000 | parallel-4 | 16.297 | 0.741 | 0.28 | 3.46 |
| pareto | 1000000 | parallel-8 | 16.432 | 2.768 | 0.28 | 3.43 |
| pareto | 1000000 | parallel-12 | 13.485 | 0.709 | 0.34 | 4.18 |
| zipf | 1000000 | std | 13.800 | 0.317 | 1.00 |  |
| zipf | 1000000 | sequential | 89.865 | 4.047 | 0.15 |  |
| zipf | 1000000 | parallel-1 | 92.555 | 10.028 | 0.15 | 1.00 |
| zipf | 1000000 | parallel-2 | 49.625 | 6.334 | 0.28 | 1.87 |
| zipf | 1000000 | parallel-4 | 25.677 | 2.093 | 0.54 | 3.60 |
| zipf | 1000000 | parallel-8 | 20.084 | 2.539 | 0.69 | 4.61 |
| zipf | 1000000 | parallel-12 | 18.267 | 1.157 | 0.76 | 5.07 |
| multimodal | 1000000 | std | 12.622 | 0.596 | 1.00 |  |
| multimodal | 1000000 | sequential | 96.482 | 2.926 | 0.13 |  |
| multimodal | 1000000 | parallel-1 | 98.421 | 6.345 | 0.13 | 1.00 |
| multimodal | 1000000 | parallel-2 | 53.168 | 2.865 | 0.24 | 1.85 |
| multimodal | 1000000 | parallel-4 | 27.665 | 3.295 | 0.46 | 3.56 |
| multimodal | 1000000 | parallel-8 | 21.661 | 2.699 | 0.58 | 4.54 |
| multimodal | 1000000 | parallel-12 | 19.620 | 1.357 | 0.64 | 5.02 |
| duplicates | 1000000 | std | 2.982 | 0.073 | 1.00 |  |
| duplicates | 1000000 | sequential | 66.214 | 2.015 | 0.05 |  |
| duplicates | 1000000 | parallel-1 | 66.284 | 5.775 | 0.04 | 1.00 |
| duplicates | 1000000 | parallel-2 | 37.688 | 3.768 | 0.08 | 1.76 |
| duplicates | 1000000 | parallel-4 | 21.343 | 4.475 | 0.14 | 3.11 |
| duplicates | 1000000 | parallel-8 | 17.128 | 0.911 | 0.17 | 3.87 |
| duplicates | 1000000 | parallel-12 | 15.111 | 1.360 | 0.20 | 4.39 |
| constant | 1000000 | std | 0.726 | 0.085 | 1.00 |  |
| constant | 1000000 | sequential | 1.417 | 0.116 | 0.51 |  |
| constant | 1000000 | parallel-1 | 1.747 | 0.076 | 0.42 | 1.00 |
| constant | 1000000 | parallel-2 | 0.996 | 0.092 | 0.73 | 1.75 |
| constant | 1000000 | parallel-4 | 0.695 | 0.140 | 1.04 | 2.51 |
| constant | 1000000 | parallel-8 | 0.684 | 0.123 | 1.06 | 2.56 |
| constant | 1000000 | parallel-12 | 0.683 | 0.137 | 1.06 | 2.56 |
| clusters | 1000000 | std | 8.550 | 0.052 | 1.00 |  |
| clusters | 1000000 | sequential | 84.077 | 2.827 | 0.10 |  |
| clusters | 1000000 | parallel-1 | 85.137 | 3.418 | 0.10 | 1.00 |
| clusters | 1000000 | parallel-2 | 45.996 | 5.270 | 0.19 | 1.85 |
| clusters | 1000000 | parallel-4 | 29.185 | 5.393 | 0.29 | 2.92 |
| clusters | 1000000 | parallel-8 | 18.335 | 1.932 | 0.47 | 4.64 |
| clusters | 1000000 | parallel-12 | 18.097 | 3.009 | 0.47 | 4.70 |
| sorted | 1000000 | std | 0.695 | 0.052 | 1.00 |  |
| sorted | 1000000 | sequential | 1.672 | 0.178 | 0.42 |  |
| sorted | 1000000 | parallel-1 | 2.204 | 0.244 | 0.32 | 1.00 |
| sorted | 1000000 | parallel-2 | 1.154 | 0.136 | 0.60 | 1.91 |
| sorted | 1000000 | parallel-4 | 0.761 | 0.094 | 0.91 | 2.90 |
| sorted | 1000000 | parallel-8 | 0.772 | 0.083 | 0.90 | 2.86 |
| sorted | 1000000 | parallel-12 | 0.765 | 0.084 | 0.91 | 2.88 |
| reverse | 1000000 | std | 1.544 | 0.104 | 1.00 |  |
| reverse | 1000000 | sequential | 2.521 | 0.149 | 0.61 |  |
| reverse | 1000000 | parallel-1 | 3.296 | 1.984 | 0.47 | 1.00 |
| reverse | 1000000 | parallel-2 | 2.190 | 0.161 | 0.71 | 1.50 |
| reverse | 1000000 | parallel-4 | 1.558 | 0.151 | 0.99 | 2.12 |
| reverse | 1000000 | parallel-8 | 1.522 | 0.121 | 1.01 | 2.17 |
| reverse | 1000000 | parallel-12 | 1.599 | 0.130 | 0.97 | 2.06 |
| uniform | 10000000 | std | 259.056 | 5.049 | 1.00 |  |
| uniform | 10000000 | sequential | 642.310 | 9.695 | 0.40 |  |
| uniform | 10000000 | parallel-1 | 652.042 | 14.080 | 0.40 | 1.00 |
| uniform | 10000000 | parallel-2 | 352.247 | 6.181 | 0.74 | 1.85 |
| uniform | 10000000 | parallel-4 | 204.212 | 12.152 | 1.27 | 3.19 |
| uniform | 10000000 | parallel-8 | 162.986 | 10.632 | 1.59 | 4.00 |
| uniform | 10000000 | parallel-12 | 151.492 | 13.831 | 1.71 | 4.30 |
| log-uniform | 10000000 | std | 301.558 | 25.727 | 1.00 |  |
| log-uniform | 10000000 | sequential | 688.602 | 32.614 | 0.44 |  |
| log-uniform | 10000000 | parallel-1 | 671.692 | 21.048 | 0.45 | 1.00 |
| log-uniform | 10000000 | parallel-2 | 376.348 | 12.407 | 0.80 | 1.78 |
| log-uniform | 10000000 | parallel-4 | 225.895 | 25.405 | 1.33 | 2.97 |
| log-uniform | 10000000 | parallel-8 | 175.766 | 17.765 | 1.72 | 3.82 |
| log-uniform | 10000000 | parallel-12 | 172.441 | 12.917 | 1.75 | 3.90 |
| normal | 10000000 | std | 295.450 | 153.041 | 1.00 |  |
| normal | 10000000 | sequential | 688.081 | 206.528 | 0.43 |  |
| normal | 10000000 | parallel-1 | 684.239 | 29.782 | 0.43 | 1.00 |
| normal | 10000000 | parallel-2 | 377.504 | 11.107 | 0.78 | 1.81 |
| normal | 10000000 | parallel-4 | 223.924 | 21.984 | 1.32 | 3.06 |
| normal | 10000000 | parallel-8 | 174.207 | 114.427 | 1.70 | 3.93 |
| normal | 10000000 | parallel-12 | 163.159 | 17.781 | 1.81 | 4.19 |
| lognormal | 10000000 | std | 237.590 | 12.372 | 1.00 |  |
| lognormal | 10000000 | sequential | 662.225 | 270.082 | 0.36 |  |
| lognormal | 10000000 | parallel-1 | 665.225 | 176.734 | 0.36 | 1.00 |
| lognormal | 10000000 | parallel-2 | 372.243 | 123.497 | 0.64 | 1.79 |
| lognormal | 10000000 | parallel-4 | 232.903 | 111.163 | 1.02 | 2.86 |
| lognormal | 10000000 | parallel-8 | 172.534 | 19.206 | 1.38 | 3.86 |
| lognormal | 10000000 | parallel-12 | 156.490 | 69.106 | 1.52 | 4.25 |
| exponential | 10000000 | std | 281.369 | 9.332 | 1.00 |  |
| exponential | 10000000 | sequential | 890.535 | 23.296 | 0.32 |  |
| exponential | 10000000 | parallel-1 | 903.454 | 25.042 | 0.31 | 1.00 |
| exponential | 10000000 | parallel-2 | 487.216 | 9.886 | 0.58 | 1.85 |
| exponential | 10000000 | parallel-4 | 282.700 | 15.280 | 1.00 | 3.20 |
| exponential | 10000000 | parallel-8 | 214.883 | 9.268 | 1.31 | 4.20 |
| exponential | 10000000 | parallel-12 | 200.374 | 17.969 | 1.40 | 4.51 |
| pareto | 10000000 | std | 70.812 | 19.684 | 1.00 |  |
| pareto | 10000000 | sequential | 558.378 | 21.363 | 0.13 |  |
| pareto | 10000000 | parallel-1 | 551.775 | 11.255 | 0.13 | 1.00 |
| pareto | 10000000 | parallel-2 | 311.554 | 19.054 | 0.23 | 1.77 |
| pareto | 10000000 | parallel-4 | 199.816 | 10.178 | 0.35 | 2.76 |
| pareto | 10000000 | parallel-8 | 153.645 | 17.967 | 0.46 | 3.59 |
| pareto | 10000000 | parallel-12 | 146.406 | 5.153 | 0.48 | 3.77 |
| zipf | 10000000 | std | 434.582 | 124.760 | 1.00 |  |
| zipf | 10000000 | sequential | 1242.887 | 32.647 | 0.35 |  |
| zipf | 10000000 | parallel-1 | 1283.036 | 60.334 | 0.34 | 1.00 |
| zipf | 10000000 | parallel-2 | 750.084 | 94.137 | 0.58 | 1.71 |
| zipf | 10000000 | parallel-4 | 459.389 | 51.625 | 0.95 | 2.79 |
| zipf | 10000000 | parallel-8 | 343.328 | 24.409 | 1.27 | 3.74 |
| zipf | 10000000 | parallel-12 | 308.233 | 31.924 | 1.41 | 4.16 |
| multimodal | 10000000 | std | 212.115 | 68.026 | 1.00 |  |
| multimodal | 10000000 | sequential | 1019.448 | 220.420 | 0.21 |  |
| multimodal | 10000000 | parallel-1 | 1014.851 | 322.180 | 0.21 | 1.00 |
| multimodal | 10000000 | parallel-2 | 562.763 | 53.102 | 0.38 | 1.80 |
| multimodal | 10000000 | parallel-4 | 330.357 | 105.068 | 0.64 | 3.07 |
| multimodal | 10000000 | parallel-8 | 225.081 | 23.568 | 0.94 | 4.51 |
| multimodal | 10000000 | parallel-12 | 209.415 | 50.111 | 1.01 | 4.85 |
| duplicates | 10000000 | std | 42.061 | 5.636 | 1.00 |  |
| duplicates | 10000000 | sequential | 673.412 | 4.052 | 0.06 |  |
| duplicates | 10000000 | parallel-1 | 681.436 | 67.041 | 0.06 | 1.00 |
| duplicates | 10000000 | parallel-2 | 385.817 | 70.517 | 0.11 | 1.77 |
| duplicates | 10000000 | parallel-4 | 241.083 | 65.354 | 0.17 | 2.83 |
| duplicates | 10000000 | parallel-8 | 165.912 | 12.034 | 0.25 | 4.11 |
| duplicates | 10000000 | parallel-12 | 152.837 | 21.300 | 0.28 | 4.46 |
| constant | 10000000 | std | 7.390 | 1.410 | 1.00 |  |
| constant | 10000000 | sequential | 14.231 | 1.006 | 0.52 |  |
| constant | 10000000 | parallel-1 | 17.550 | 2.172 | 0.42 | 1.00 |
| constant | 10000000 | parallel-2 | 9.376 | 2.462 | 0.79 | 1.87 |
| constant | 10000000 | parallel-4 | 5.217 | 0.126 | 1.42 | 3.36 |
| constant | 10000000 | parallel-8 | 4.977 | 0.700 | 1.48 | 3.53 |
| constant | 10000000 | parallel-12 | 5.013 | 0.470 | 1.47 | 3.50 |
| clusters | 10000000 | std | 117.610 | 3.000 | 1.00 |  |
| clusters | 10000000 | sequential | 861.796 | 14.957 | 0.14 |  |
| clusters | 10000000 | parallel-1 | 861.182 | 7.475 | 0.14 | 1.00 |
| clusters | 10000000 | parallel-2 | 455.425 | 7.223 | 0.26 | 1.89 |
| clusters | 10000000 | parallel-4 | 270.316 | 10.835 | 0.44 | 3.19 |
| clusters | 10000000 | parallel-8 | 181.304 | 8.292 | 0.65 | 4.75 |
| clusters | 10000000 | parallel-12 | 167.197 | 4.979 | 0.70 | 5.15 |
| sorted | 10000000 | std | 7.242 | 0.273 | 1.00 |  |
| sorted | 10000000 | sequential | 16.487 | 0.538 | 0.44 |  |
| sorted | 10000000 | parallel-1 | 22.393 | 3.686 | 0.32 | 1.00 |
| sorted | 10000000 | parallel-2 | 11.205 | 0.876 | 0.65 | 2.00 |
| sorted | 10000000 | parallel-4 | 6.167 | 0.356 | 1.17 | 3.63 |
| sorted | 10000000 | parallel-8 | 5.173 | 0.605 | 1.40 | 4.33 |
| sorted | 10000000 | parallel-12 | 4.931 | 0.227 | 1.47 | 4.54 |
| reverse | 10000000 | std | 19.971 | 15.214 | 1.00 |  |
| reverse | 10000000 | sequential | 28.797 | 1.142 | 0.69 |  |
| reverse | 10000000 | parallel-1 | 43.754 | 20.298 | 0.46 | 1.00 |
| reverse | 10000000 | parallel-2 | 22.789 | 18.016 | 0.88 | 1.92 |
| reverse | 10000000 | parallel-4 | 17.610 | 10.590 | 1.13 | 2.48 |
| reverse | 10000000 | parallel-8 | 16.071 | 3.440 | 1.24 | 2.72 |
| reverse | 10000000 | parallel-12 | 16.765 | 11.563 | 1.19 | 2.61 |
