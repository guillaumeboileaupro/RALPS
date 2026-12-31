| Keys | CPU sorter | CPU ms | GPU ms | GPU split nodes | GPU submissions | Routed | Faster |
|---:|---|---:|---:|---:|---:|---|---|
| 256 | std | 0.002 | 0.863 | 0 | 1 | cpu | cpu |
| 256 | parallel | 0.002 | 0.863 | 0 | 1 | cpu | cpu |
| 1024 | std | 0.008 | 1.177 | 0 | 1 | cpu | cpu |
| 1024 | parallel | 0.008 | 1.177 | 0 | 1 | cpu | cpu |
| 4096 | std | 0.039 | 2.311 | 0 | 1 | cpu | cpu |
| 4096 | parallel | 0.039 | 2.311 | 0 | 1 | cpu | cpu |
| 16384 | std | 0.212 | 7.699 | 0 | 1 | cpu | cpu |
| 16384 | parallel | 0.212 | 7.699 | 0 | 1 | cpu | cpu |
| 65536 | std | 0.969 | 28.887 | 1 | 4 | cpu | cpu |
| 65536 | parallel | 0.991 | 28.887 | 1 | 4 | cpu | cpu |
| 262144 | std | 4.350 | 66.319 | 1 | 4 | cpu | cpu |
| 262144 | parallel | 5.737 | 66.319 | 1 | 4 | cpu | cpu |
| 1048576 | std | 20.774 | 243.127 | 1 | 4 | cpu | cpu |
| 1048576 | parallel | 14.098 | 243.127 | 1 | 4 | cpu | cpu |
| 2097152 | std | 45.358 | 550.858 | 1 | 4 | cpu | cpu |
| 2097152 | parallel | 25.169 | 550.858 | 1 | 4 | cpu | cpu |

| Line | Fixed ms | ns per byte |
|---|---:|---:|
| std | -0.412 | 2.683 |
| parallel | 0.496 | 1.512 |
| gpu | 0.743 | 32.019 |

The GPU median is lower in 0 of 16 comparisons.
Router and measured winner agree in 16 of 16 comparisons.
GPU cheaper than std: never.
GPU cheaper than parallel: never.
