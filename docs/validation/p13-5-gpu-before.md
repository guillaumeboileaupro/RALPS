| Keys | CPU sorter | CPU ms | GPU ms | GPU split nodes | GPU submissions | Routed | Faster |
|---:|---|---:|---:|---:|---:|---|---|
| 256 | std | 0.003 | 0.837 | 0 | 1 | gpu | cpu |
| 256 | parallel | 0.010 | 0.837 | 0 | 1 | gpu | cpu |
| 1024 | std | 0.008 | 1.175 | 0 | 1 | gpu | cpu |
| 1024 | parallel | 0.018 | 1.175 | 0 | 1 | gpu | cpu |
| 4096 | std | 0.040 | 2.393 | 0 | 1 | gpu | cpu |
| 4096 | parallel | 0.108 | 2.393 | 0 | 1 | gpu | cpu |
| 16384 | std | 0.217 | 18.754 | 1 | 4 | gpu | cpu |
| 16384 | parallel | 0.614 | 18.754 | 1 | 4 | gpu | cpu |
| 65536 | std | 0.964 | 23.283 | 1 | 4 | cpu | cpu |
| 65536 | parallel | 1.987 | 23.283 | 1 | 4 | cpu | cpu |
| 262144 | std | 4.358 | 64.136 | 1 | 4 | cpu | cpu |
| 262144 | parallel | 5.860 | 64.136 | 1 | 4 | cpu | cpu |
| 1048576 | std | 20.818 | 1005.736 | 105 | 316 | cpu | cpu |
| 1048576 | parallel | 13.817 | 1005.736 | 105 | 316 | cpu | cpu |
| 2097152 | std | 44.388 | 2529.639 | 250 | 751 | cpu | cpu |
| 2097152 | parallel | 25.508 | 2529.639 | 250 | 751 | cpu | cpu |

| Line | Fixed ms | ns per byte |
|---|---:|---:|
| std | -0.355 | 2.633 |
| parallel | 0.726 | 1.506 |
| gpu | -61.269 | 147.922 |

The GPU median is lower in 0 of 16 comparisons.
Router and measured winner agree in 8 of 16 comparisons.
GPU cheaper than std: below 52408 keys.
GPU cheaper than parallel: below 52927 keys.
