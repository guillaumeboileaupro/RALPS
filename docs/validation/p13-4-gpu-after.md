| Keys | CPU sorter | CPU ms | GPU ms | GPU split nodes | GPU submissions | Routed | Faster |
|---:|---|---:|---:|---:|---:|---|---|
| 1000000 | std | 19.969 | 213.167 | 1 | 4 | cpu | cpu |
| 1000000 | parallel | 14.071 | 213.167 | 1 | 4 | cpu | cpu |
| 1048576 | std | 21.608 | 259.658 | 1 | 4 | cpu | cpu |
| 1048576 | parallel | 14.824 | 259.658 | 1 | 4 | cpu | cpu |
| 2097152 | std | 45.033 | 593.428 | 1 | 4 | cpu | cpu |
| 2097152 | parallel | 25.319 | 593.428 | 1 | 4 | cpu | cpu |

| Line | Fixed ms | ns per byte |
|---|---:|---:|
| std | -2.381 | 2.827 |
| parallel | 4.058 | 1.268 |
| gpu | -105.762 | 41.716 |

The GPU median is lower in 0 of 6 comparisons.
Router and measured winner agree in 6 of 6 comparisons.
GPU cheaper than std: below 332293 keys, outside the measured sizes: an extrapolation of the lines.
GPU cheaper than parallel: below 339383 keys, outside the measured sizes: an extrapolation of the lines.
