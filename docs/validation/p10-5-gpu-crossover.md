| Keys | CPU sorter | CPU ms | GPU ms | GPU split nodes | GPU submissions | Routed | Faster |
|---:|---|---:|---:|---:|---:|---|---|
| 256 | std | 0.003 | 0.901 | 0 | 1 | gpu | cpu |
| 256 | parallel | 0.010 | 0.901 | 0 | 1 | gpu | cpu |
| 1024 | std | 0.009 | 1.231 | 0 | 1 | gpu | cpu |
| 1024 | parallel | 0.020 | 1.231 | 0 | 1 | gpu | cpu |
| 4096 | std | 0.041 | 1.842 | 0 | 1 | gpu | cpu |
| 4096 | parallel | 0.062 | 1.842 | 0 | 1 | gpu | cpu |
| 16384 | std | 0.225 | 13.573 | 1 | 4 | gpu | cpu |
| 16384 | parallel | 0.691 | 13.573 | 1 | 4 | gpu | cpu |
| 65536 | std | 0.952 | 21.542 | 1 | 4 | cpu | cpu |
| 65536 | parallel | 2.031 | 21.542 | 1 | 4 | cpu | cpu |
| 262144 | std | 5.305 | 74.559 | 1 | 4 | cpu | cpu |
| 262144 | parallel | 6.169 | 74.559 | 1 | 4 | cpu | cpu |
| 1048576 | std | 23.644 | 1169.637 | 105 | 316 | cpu | cpu |
| 1048576 | parallel | 14.486 | 1169.637 | 105 | 316 | cpu | cpu |
| 2097152 | std | 56.937 | 2872.882 | 250 | 751 | cpu | cpu |
| 2097152 | parallel | 30.624 | 2872.882 | 250 | 751 | cpu | cpu |

| Line | Fixed ms | ns per byte |
|---|---:|---:|
| std | -0.735 | 3.326 |
| parallel | 0.545 | 1.779 |
| gpu | -70.021 | 168.673 |

The GPU median is lower in 0 of 16 comparisons.
Router and measured winner agree in 8 of 16 comparisons.
GPU cheaper than std: below 52379 keys.
GPU cheaper than parallel: below 52852 keys.
