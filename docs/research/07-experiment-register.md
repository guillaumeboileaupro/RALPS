# Experiment register
No empirical RALPS tests were executed in the design conversation. All displayed charts were analytical or illustrative. Preserve them as reproducible scenarios, not measurements.

| ID | Experiment | Expected evidence |
|---|---|---|
| E01 | Scaling p=1,2,4,8,16,32,64 | Ideal, sqrt, Amdahl f=.1, power-law curves |
| E02 | Log-uniform [1,1000], p=4,8,16 | Linear vs geometric bin mass, maximum load, ideal local speedup |
| E03 | Recursive overload example | 1M keys, 8 cores, 10% tolerance; refine overloaded bins |
| E04 | Union boundaries [1,100], B=4..16 | Exact ordered union and marginal consistency |
| E05 | CPU scaling scenarios | alpha=.5,.7,.85,.95,1; overhead 0..20% |
| E06 | GPU bandwidth model | 1..1000M keys, CPU 20..200 GB/s, GPU 100..3000 GB/s, PCIe 5..65 GB/s, 1..16 passes, resident/nonresident |
| E07 | Correctness | Compare every result with trusted sort, permutation, edge cases |
| E08 | Distribution robustness | All distributions in BENCHMARKS.md |
| E09 | Ablation | Linear, log, union, recursion, scheduling, SIMD, GPU routing |
| E10 | Literature and novelty | Compare existing radix/sample/bucket sorting; no unsupported novelty claim |

Prospects: automatic per-block bin count and grid selection, cache-aware overdecomposition, binary exponent profiling, quantile estimation, bounded recursive refinement, direct output placement, CPU/GPU cost routing, reproducible scientific report. Investigate memory traffic and skew before optimization. A failure to outperform baselines is a valid result.
