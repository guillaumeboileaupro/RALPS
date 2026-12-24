| Input | Keys | Sorter | Median ms | IQR ms | Speedup over std |
|---|---:|---|---:|---:|---:|
| uniform | 1000000 | std | 23.57 | 9.36 | 1.00 |
| uniform | 1000000 | sequential | 71.93 | 7.53 | 0.33 |
| uniform | 1000000 | parallel-12 | 14.41 | 2.84 | 1.64 |
| uniform | 1000000 | gpu | 220.81 | 39.65 | 0.11 |
| log-uniform | 1000000 | std | 22.65 | 10.38 | 1.00 |
| log-uniform | 1000000 | sequential | 74.85 | 5.72 | 0.30 |
| log-uniform | 1000000 | parallel-12 | 15.99 | 4.96 | 1.42 |
| log-uniform | 1000000 | gpu | 254.40 | 28.92 | 0.09 |
| zipf | 1000000 | std | 15.64 | 3.62 | 1.00 |
| zipf | 1000000 | sequential | 94.63 | 10.21 | 0.17 |
| zipf | 1000000 | parallel-12 | 18.89 | 2.04 | 0.83 |
| zipf | 1000000 | gpu | 305.41 | 26.63 | 0.05 |
| clusters | 1000000 | std | 14.77 | 4.91 | 1.00 |
| clusters | 1000000 | sequential | 100.80 | 4.04 | 0.15 |
| clusters | 1000000 | parallel-12 | 20.85 | 2.14 | 0.71 |
| clusters | 1000000 | gpu | 487.10 | 25.31 | 0.03 |
| constant | 1000000 | std | 0.71 | 0.03 | 1.00 |
| constant | 1000000 | sequential | 3.17 | 0.13 | 0.22 |
| constant | 1000000 | parallel-12 | 0.89 | 0.07 | 0.80 |
| constant | 1000000 | gpu | 21.42 | 5.76 | 0.03 |
| sorted | 1000000 | std | 0.66 | 0.02 | 1.00 |
| sorted | 1000000 | sequential | 54.77 | 3.03 | 0.01 |
| sorted | 1000000 | parallel-12 | 11.23 | 0.75 | 0.06 |
| sorted | 1000000 | gpu | 310.28 | 23.21 | 0.00 |
