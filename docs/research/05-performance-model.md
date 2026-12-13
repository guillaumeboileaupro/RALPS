# Performance model

S(p)=T(1)/T(p), E=S/p. Compare sqrt(p), p^.7, p^.85, p^.95, ideal p and Amdahl 1/(f+(1-f)/p). Fit alpha only before saturation; report absolute times. With additive normalized overhead h, illustrative S=1/(p^-alpha+h). For D bytes and m read/write passes, CPU traffic time=2Dm/Bcpu, GPU resident=2Dm/Bgpu, transferred adds 2D/Bpcie. For 100M 64-bit keys, six passes, 80/1000/25 GB/s: 120ms CPU, 9.6ms GPU resident, 73.6ms transferred. Excludes compute and latency. These are analytical estimates, not measured gains. One RALPS split level moves 4D key bytes, which is two read/write passes in this model (METHOD.md, Lemma 8). Six passes therefore represent three split levels, without leaf sorts or final copies.

| Workers | sqrt | alpha .7 | alpha .85 | alpha .95 | ideal |
|---:|---:|---:|---:|---:|---:|
| 1 | 1.00 | 1.00 | 1.00 | 1.00 | 1 |
| 2 | 1.41 | 1.62 | 1.80 | 1.93 | 2 |
| 4 | 2.00 | 2.64 | 3.25 | 3.73 | 4 |
| 8 | 2.83 | 4.29 | 5.86 | 7.21 | 8 |
| 16 | 4.00 | 6.96 | 10.56 | 13.93 | 16 |
| 32 | 5.66 | 11.31 | 19.03 | 26.91 | 32 |
| 64 | 8.00 | 18.38 | 34.30 | 51.98 | 64 |
