| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std | Speedup over 1 worker |
|---|---:|---|---:|---:|---:|---:|
| uniform | 1000000 | std | 20.576 | 5.879 | 1.00 |  |
| uniform | 1000000 | sequential | 70.636 | 7.950 | 0.29 |  |
| uniform | 1000000 | parallel-1 | 64.430 | 11.001 | 0.32 | 1.00 |
| uniform | 1000000 | parallel-2 | 33.590 | 4.946 | 0.61 | 1.92 |
| uniform | 1000000 | parallel-4 | 21.418 | 4.484 | 0.96 | 3.01 |
| uniform | 1000000 | parallel-8 | 14.735 | 0.556 | 1.40 | 4.37 |
| uniform | 1000000 | parallel-12 | 14.153 | 4.577 | 1.45 | 4.55 |
| log-uniform | 1000000 | std | 25.148 | 16.779 | 1.00 |  |
| log-uniform | 1000000 | sequential | 63.551 | 8.324 | 0.40 |  |
| log-uniform | 1000000 | parallel-1 | 71.832 | 14.911 | 0.35 | 1.00 |
| log-uniform | 1000000 | parallel-2 | 32.920 | 1.608 | 0.76 | 2.18 |
| log-uniform | 1000000 | parallel-4 | 23.311 | 6.841 | 1.08 | 3.08 |
| log-uniform | 1000000 | parallel-8 | 15.955 | 6.182 | 1.58 | 4.50 |
| log-uniform | 1000000 | parallel-12 | 14.481 | 0.836 | 1.74 | 4.96 |
| normal | 1000000 | std | 18.346 | 0.350 | 1.00 |  |
| normal | 1000000 | sequential | 65.780 | 9.884 | 0.28 |  |
| normal | 1000000 | parallel-1 | 67.297 | 6.953 | 0.27 | 1.00 |
| normal | 1000000 | parallel-2 | 37.633 | 6.706 | 0.49 | 1.79 |
| normal | 1000000 | parallel-4 | 21.719 | 1.456 | 0.84 | 3.10 |
| normal | 1000000 | parallel-8 | 14.232 | 4.017 | 1.29 | 4.73 |
| normal | 1000000 | parallel-12 | 13.418 | 4.485 | 1.37 | 5.02 |
| lognormal | 1000000 | std | 21.954 | 7.915 | 1.00 |  |
| lognormal | 1000000 | sequential | 64.397 | 13.267 | 0.34 |  |
| lognormal | 1000000 | parallel-1 | 67.593 | 12.711 | 0.32 | 1.00 |
| lognormal | 1000000 | parallel-2 | 37.455 | 7.930 | 0.59 | 1.80 |
| lognormal | 1000000 | parallel-4 | 21.818 | 9.082 | 1.01 | 3.10 |
| lognormal | 1000000 | parallel-8 | 15.155 | 7.585 | 1.45 | 4.46 |
| lognormal | 1000000 | parallel-12 | 13.546 | 2.072 | 1.62 | 4.99 |
| exponential | 1000000 | std | 19.489 | 3.933 | 1.00 |  |
| exponential | 1000000 | sequential | 65.786 | 8.877 | 0.30 |  |
| exponential | 1000000 | parallel-1 | 71.114 | 9.619 | 0.27 | 1.00 |
| exponential | 1000000 | parallel-2 | 31.777 | 0.718 | 0.61 | 2.24 |
| exponential | 1000000 | parallel-4 | 23.505 | 2.710 | 0.83 | 3.03 |
| exponential | 1000000 | parallel-8 | 14.717 | 8.112 | 1.32 | 4.83 |
| exponential | 1000000 | parallel-12 | 13.738 | 1.039 | 1.42 | 5.18 |
| pareto | 1000000 | std | 4.869 | 1.686 | 1.00 |  |
| pareto | 1000000 | sequential | 51.363 | 5.495 | 0.09 |  |
| pareto | 1000000 | parallel-1 | 64.669 | 3.554 | 0.08 | 1.00 |
| pareto | 1000000 | parallel-2 | 33.030 | 10.748 | 0.15 | 1.96 |
| pareto | 1000000 | parallel-4 | 17.122 | 3.468 | 0.28 | 3.78 |
| pareto | 1000000 | parallel-8 | 15.537 | 2.048 | 0.31 | 4.16 |
| pareto | 1000000 | parallel-12 | 14.791 | 1.474 | 0.33 | 4.37 |
| zipf | 1000000 | std | 13.684 | 2.063 | 1.00 |  |
| zipf | 1000000 | sequential | 90.809 | 6.706 | 0.15 |  |
| zipf | 1000000 | parallel-1 | 98.936 | 7.352 | 0.14 | 1.00 |
| zipf | 1000000 | parallel-2 | 49.431 | 12.313 | 0.28 | 2.00 |
| zipf | 1000000 | parallel-4 | 28.231 | 10.876 | 0.48 | 3.50 |
| zipf | 1000000 | parallel-8 | 20.169 | 3.632 | 0.68 | 4.91 |
| zipf | 1000000 | parallel-12 | 19.007 | 2.269 | 0.72 | 5.21 |
| multimodal | 1000000 | std | 12.304 | 5.474 | 1.00 |  |
| multimodal | 1000000 | sequential | 103.356 | 5.418 | 0.12 |  |
| multimodal | 1000000 | parallel-1 | 103.065 | 7.994 | 0.12 | 1.00 |
| multimodal | 1000000 | parallel-2 | 52.867 | 9.028 | 0.23 | 1.95 |
| multimodal | 1000000 | parallel-4 | 29.254 | 6.288 | 0.42 | 3.52 |
| multimodal | 1000000 | parallel-8 | 21.833 | 6.028 | 0.56 | 4.72 |
| multimodal | 1000000 | parallel-12 | 21.111 | 4.337 | 0.58 | 4.88 |
| duplicates | 1000000 | std | 3.608 | 1.080 | 1.00 |  |
| duplicates | 1000000 | sequential | 72.900 | 6.796 | 0.05 |  |
| duplicates | 1000000 | parallel-1 | 69.047 | 10.639 | 0.05 | 1.00 |
| duplicates | 1000000 | parallel-2 | 39.352 | 3.355 | 0.09 | 1.75 |
| duplicates | 1000000 | parallel-4 | 24.794 | 8.453 | 0.15 | 2.78 |
| duplicates | 1000000 | parallel-8 | 16.958 | 7.737 | 0.21 | 4.07 |
| duplicates | 1000000 | parallel-12 | 16.980 | 2.352 | 0.21 | 4.07 |
| constant | 1000000 | std | 0.674 | 0.040 | 1.00 |  |
| constant | 1000000 | sequential | 3.042 | 0.031 | 0.22 |  |
| constant | 1000000 | parallel-1 | 3.183 | 0.089 | 0.21 | 1.00 |
| constant | 1000000 | parallel-2 | 1.735 | 0.034 | 0.39 | 1.83 |
| constant | 1000000 | parallel-4 | 1.015 | 0.059 | 0.66 | 3.14 |
| constant | 1000000 | parallel-8 | 0.887 | 0.103 | 0.76 | 3.59 |
| constant | 1000000 | parallel-12 | 0.902 | 0.046 | 0.75 | 3.53 |
| clusters | 1000000 | std | 7.979 | 0.285 | 1.00 |  |
| clusters | 1000000 | sequential | 87.331 | 6.623 | 0.09 |  |
| clusters | 1000000 | parallel-1 | 89.189 | 3.289 | 0.09 | 1.00 |
| clusters | 1000000 | parallel-2 | 47.784 | 8.660 | 0.17 | 1.87 |
| clusters | 1000000 | parallel-4 | 32.490 | 4.568 | 0.25 | 2.75 |
| clusters | 1000000 | parallel-8 | 18.118 | 1.315 | 0.44 | 4.92 |
| clusters | 1000000 | parallel-12 | 18.198 | 7.243 | 0.44 | 4.90 |
| sorted | 1000000 | std | 0.654 | 0.034 | 1.00 |  |
| sorted | 1000000 | sequential | 54.138 | 9.505 | 0.01 |  |
| sorted | 1000000 | parallel-1 | 49.150 | 4.369 | 0.01 | 1.00 |
| sorted | 1000000 | parallel-2 | 25.874 | 5.272 | 0.03 | 1.90 |
| sorted | 1000000 | parallel-4 | 17.175 | 5.048 | 0.04 | 2.86 |
| sorted | 1000000 | parallel-8 | 11.931 | 2.507 | 0.05 | 4.12 |
| sorted | 1000000 | parallel-12 | 11.297 | 0.973 | 0.06 | 4.35 |
| reverse | 1000000 | std | 1.443 | 0.758 | 1.00 |  |
| reverse | 1000000 | sequential | 52.416 | 11.233 | 0.03 |  |
| reverse | 1000000 | parallel-1 | 50.785 | 7.801 | 0.03 | 1.00 |
| reverse | 1000000 | parallel-2 | 28.307 | 8.524 | 0.05 | 1.79 |
| reverse | 1000000 | parallel-4 | 20.011 | 1.303 | 0.07 | 2.54 |
| reverse | 1000000 | parallel-8 | 11.201 | 0.381 | 0.13 | 4.53 |
| reverse | 1000000 | parallel-12 | 10.961 | 0.756 | 0.13 | 4.63 |
| uniform | 10000000 | std | 277.834 | 18.453 | 1.00 |  |
| uniform | 10000000 | sequential | 709.489 | 22.000 | 0.39 |  |
| uniform | 10000000 | parallel-1 | 695.382 | 25.885 | 0.40 | 1.00 |
| uniform | 10000000 | parallel-2 | 382.649 | 13.780 | 0.73 | 1.82 |
| uniform | 10000000 | parallel-4 | 229.732 | 17.993 | 1.21 | 3.03 |
| uniform | 10000000 | parallel-8 | 187.572 | 15.670 | 1.48 | 3.71 |
| uniform | 10000000 | parallel-12 | 179.763 | 15.217 | 1.55 | 3.87 |
| log-uniform | 10000000 | std | 280.472 | 34.719 | 1.00 |  |
| log-uniform | 10000000 | sequential | 711.288 | 13.792 | 0.39 |  |
| log-uniform | 10000000 | parallel-1 | 715.864 | 26.204 | 0.39 | 1.00 |
| log-uniform | 10000000 | parallel-2 | 409.195 | 34.192 | 0.69 | 1.75 |
| log-uniform | 10000000 | parallel-4 | 230.233 | 18.979 | 1.22 | 3.11 |
| log-uniform | 10000000 | parallel-8 | 202.232 | 19.280 | 1.39 | 3.54 |
| log-uniform | 10000000 | parallel-12 | 182.124 | 11.814 | 1.54 | 3.93 |
| normal | 10000000 | std | 289.519 | 14.113 | 1.00 |  |
| normal | 10000000 | sequential | 729.147 | 27.211 | 0.40 |  |
| normal | 10000000 | parallel-1 | 730.134 | 44.112 | 0.40 | 1.00 |
| normal | 10000000 | parallel-2 | 401.473 | 21.081 | 0.72 | 1.82 |
| normal | 10000000 | parallel-4 | 243.249 | 13.427 | 1.19 | 3.00 |
| normal | 10000000 | parallel-8 | 195.104 | 11.743 | 1.48 | 3.74 |
| normal | 10000000 | parallel-12 | 177.026 | 28.887 | 1.64 | 4.12 |
| lognormal | 10000000 | std | 229.215 | 30.411 | 1.00 |  |
| lognormal | 10000000 | sequential | 704.034 | 30.638 | 0.33 |  |
| lognormal | 10000000 | parallel-1 | 700.679 | 18.364 | 0.33 | 1.00 |
| lognormal | 10000000 | parallel-2 | 385.433 | 30.030 | 0.59 | 1.82 |
| lognormal | 10000000 | parallel-4 | 237.571 | 31.260 | 0.96 | 2.95 |
| lognormal | 10000000 | parallel-8 | 197.656 | 15.097 | 1.16 | 3.54 |
| lognormal | 10000000 | parallel-12 | 173.599 | 13.403 | 1.32 | 4.04 |
| exponential | 10000000 | std | 281.184 | 4.048 | 1.00 |  |
| exponential | 10000000 | sequential | 936.414 | 13.634 | 0.30 |  |
| exponential | 10000000 | parallel-1 | 938.619 | 14.043 | 0.30 | 1.00 |
| exponential | 10000000 | parallel-2 | 520.526 | 20.254 | 0.54 | 1.80 |
| exponential | 10000000 | parallel-4 | 291.830 | 19.801 | 0.96 | 3.22 |
| exponential | 10000000 | parallel-8 | 231.934 | 10.211 | 1.21 | 4.05 |
| exponential | 10000000 | parallel-12 | 226.155 | 6.851 | 1.24 | 4.15 |
| pareto | 10000000 | std | 73.234 | 15.349 | 1.00 |  |
| pareto | 10000000 | sequential | 573.124 | 11.335 | 0.13 |  |
| pareto | 10000000 | parallel-1 | 588.451 | 13.106 | 0.12 | 1.00 |
| pareto | 10000000 | parallel-2 | 328.851 | 25.775 | 0.22 | 1.79 |
| pareto | 10000000 | parallel-4 | 190.722 | 21.105 | 0.38 | 3.09 |
| pareto | 10000000 | parallel-8 | 157.335 | 12.409 | 0.47 | 3.74 |
| pareto | 10000000 | parallel-12 | 155.635 | 8.009 | 0.47 | 3.78 |
| zipf | 10000000 | std | 184.074 | 21.323 | 1.00 |  |
| zipf | 10000000 | sequential | 918.693 | 87.088 | 0.20 |  |
| zipf | 10000000 | parallel-1 | 961.895 | 61.563 | 0.19 | 1.00 |
| zipf | 10000000 | parallel-2 | 492.524 | 36.184 | 0.37 | 1.95 |
| zipf | 10000000 | parallel-4 | 285.546 | 32.306 | 0.64 | 3.37 |
| zipf | 10000000 | parallel-8 | 225.701 | 36.008 | 0.82 | 4.26 |
| zipf | 10000000 | parallel-12 | 186.785 | 19.253 | 0.99 | 5.15 |
| multimodal | 10000000 | std | 167.935 | 18.270 | 1.00 |  |
| multimodal | 10000000 | sequential | 988.556 | 6.660 | 0.17 |  |
| multimodal | 10000000 | parallel-1 | 996.341 | 8.210 | 0.17 | 1.00 |
| multimodal | 10000000 | parallel-2 | 530.003 | 5.274 | 0.32 | 1.88 |
| multimodal | 10000000 | parallel-4 | 296.080 | 9.013 | 0.57 | 3.37 |
| multimodal | 10000000 | parallel-8 | 205.301 | 15.187 | 0.82 | 4.85 |
| multimodal | 10000000 | parallel-12 | 181.834 | 15.155 | 0.92 | 5.48 |
| duplicates | 10000000 | std | 43.246 | 10.696 | 1.00 |  |
| duplicates | 10000000 | sequential | 673.065 | 4.601 | 0.06 |  |
| duplicates | 10000000 | parallel-1 | 671.160 | 5.975 | 0.06 | 1.00 |
| duplicates | 10000000 | parallel-2 | 384.317 | 11.431 | 0.11 | 1.75 |
| duplicates | 10000000 | parallel-4 | 229.597 | 4.111 | 0.19 | 2.92 |
| duplicates | 10000000 | parallel-8 | 166.035 | 6.055 | 0.26 | 4.04 |
| duplicates | 10000000 | parallel-12 | 146.150 | 4.222 | 0.30 | 4.59 |
| constant | 10000000 | std | 7.950 | 1.240 | 1.00 |  |
| constant | 10000000 | sequential | 31.849 | 2.900 | 0.25 |  |
| constant | 10000000 | parallel-1 | 32.880 | 2.968 | 0.24 | 1.00 |
| constant | 10000000 | parallel-2 | 16.572 | 1.231 | 0.48 | 1.98 |
| constant | 10000000 | parallel-4 | 10.952 | 0.967 | 0.73 | 3.00 |
| constant | 10000000 | parallel-8 | 7.262 | 0.696 | 1.09 | 4.53 |
| constant | 10000000 | parallel-12 | 5.971 | 1.086 | 1.33 | 5.51 |
| clusters | 10000000 | std | 118.026 | 3.920 | 1.00 |  |
| clusters | 10000000 | sequential | 862.939 | 5.770 | 0.14 |  |
| clusters | 10000000 | parallel-1 | 867.707 | 9.303 | 0.14 | 1.00 |
| clusters | 10000000 | parallel-2 | 455.206 | 6.425 | 0.26 | 1.91 |
| clusters | 10000000 | parallel-4 | 256.824 | 6.953 | 0.46 | 3.38 |
| clusters | 10000000 | parallel-8 | 184.817 | 13.371 | 0.64 | 4.69 |
| clusters | 10000000 | parallel-12 | 165.375 | 9.949 | 0.71 | 5.25 |
| sorted | 10000000 | std | 6.918 | 1.831 | 1.00 |  |
| sorted | 10000000 | sequential | 480.540 | 7.205 | 0.01 |  |
| sorted | 10000000 | parallel-1 | 477.669 | 10.329 | 0.01 | 1.00 |
| sorted | 10000000 | parallel-2 | 266.907 | 4.280 | 0.03 | 1.79 |
| sorted | 10000000 | parallel-4 | 160.190 | 11.008 | 0.04 | 2.98 |
| sorted | 10000000 | parallel-8 | 124.289 | 6.947 | 0.06 | 3.84 |
| sorted | 10000000 | parallel-12 | 118.254 | 7.479 | 0.06 | 4.04 |
| reverse | 10000000 | std | 20.032 | 6.181 | 1.00 |  |
| reverse | 10000000 | sequential | 485.840 | 21.597 | 0.04 |  |
| reverse | 10000000 | parallel-1 | 493.407 | 46.900 | 0.04 | 1.00 |
| reverse | 10000000 | parallel-2 | 268.058 | 11.773 | 0.07 | 1.84 |
| reverse | 10000000 | parallel-4 | 165.536 | 4.031 | 0.12 | 2.98 |
| reverse | 10000000 | parallel-8 | 131.414 | 17.903 | 0.15 | 3.75 |
| reverse | 10000000 | parallel-12 | 138.811 | 27.371 | 0.14 | 3.55 |
