# Experiment register

| ID | Question | Evidence |
|---|---|---|
| E01 | Scaling | Raw times and alpha. Partial: [CPU worker scaling](14-worker-scaling.md), [scaling matrix](25-scaling-matrix.md) and [raw timings with hardware](27-raw-timings.md) with [intervals of one run](28-uncertainty.md), without alpha |
| E02 | Log-uniform balance | Exact bin masses |
| E03 | Recursive overload | Depth and occupancy |
| E04 | Union correctness | Boundary oracle |
| E05 | CPU overhead | Phase timing. Partial: [first split](14-worker-scaling.md), [profile on one thread](15-scalar-profile.md), [faster cell search](16-cell-search.md) and [score of each node](17-node-workers.md). Memory bandwidth on one CPU: [cache and bandwidth](18-cache-bandwidth.md) |
| E06 | GPU bandwidth | Resident and transfer-inclusive times. Partial: [transfer-inclusive GPU sort](19-gpu-baselines.md) on an integrated GPU, without resident times; [transfer and launch costs](20-gpu-costs.md); [crossover](23-gpu-crossover.md) |
| E07 | Correctness | Differential results. [Correctness matrix](24-correctness-matrix.md): 22,176 cells up to 1,000,000 keys, no failure |
| E08 | Distribution robustness | Full matrix. Partial: [scaling matrix](25-scaling-matrix.md), u64 keys, 13 inputs, 1,000 to 10,000,000 keys |
| E09 | Ablation | Matched variant comparisons. Partial: [matched grid ablations](26-matched-ablations.md), one thread, 1,000,000 keys; sampled splitters beat the union grid |
| E10 | Novelty | [Targeted review](13-prior-art.md), not a systematic search |

The other experiments are pending empirical execution. Analytical scripts are retained separately.
