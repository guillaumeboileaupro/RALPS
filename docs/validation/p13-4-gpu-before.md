| Keys | CPU sorter | CPU ms | GPU ms | GPU split nodes | GPU submissions | Routed | Faster |
|---:|---|---:|---:|---:|---:|---|---|
| 1000000 | std | 25.784 | 190.555 | 1 | 4 | cpu | cpu |
| 1000000 | parallel | 16.710 | 190.555 | 1 | 4 | cpu | cpu |
| 1048576 | std | 22.410 | 1045.569 | 105 | 316 | cpu | cpu |
| 1048576 | parallel | 16.428 | 1045.569 | 105 | 316 | cpu | cpu |
| 2097152 | std | 47.933 | 2638.182 | 250 | 751 | cpu | cpu |
| 2097152 | parallel | 27.655 | 2638.182 | 250 | 751 | cpu | cpu |

| Line | Fixed ms | ns per byte |
|---|---:|---:|
| std | 1.534 | 2.760 |
| parallel | 6.019 | 1.289 |
| gpu | -1343.939 | 238.382 |

The GPU median is lower in 0 of 6 comparisons.
Router and measured winner agree in 6 of 6 comparisons.
GPU cheaper than std: below 713788 keys, outside the measured sizes: an extrapolation of the lines.
GPU cheaper than parallel: below 711724 keys, outside the measured sizes: an extrapolation of the lines.
