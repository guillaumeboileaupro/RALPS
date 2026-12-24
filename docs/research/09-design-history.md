# Algorithm design rationale
This is a reconstruction of the visible design discussion, not a verbatim transcript.
1. User asks whether parallel CPU sorting exists. Discuss parallel merge, quick, radix, sample and bitonic sorting; merge example input 8,3,7,1,9,2,6,4,5,0,12,10; four independent chunks then two merge levels. Bottlenecks: memory, cache, synchronization, merging, balance and movement.
2. User proposes square-root core scaling. Compare ideal p, sqrt(p), Amdahl with 10% serial fraction; fit exponent alpha.
3. User agrees to explore new algorithm. Rank-based placement example 8,2,7,1,5,3 -> 1,2,3,5,7,8; naive quadratic cost. Focus on integers and floats, not arbitrary objects.
4. Use high bits for ordered partitions (32-bit keys, 8 cores, 3 high bits). Example uniform loads 12,13,12,13,12,13,12,13 percent versus skewed 3,5,8,56,17,5,4,2 percent. Local sort speed bound under linear cost is 100/max(load). No comparative merge.
5. User requests logarithmic profile for nonuniform data. Log-uniform example [1,1000], inverse CDF boundaries, compare linear/geometric masses at 4,8,16 cores. Generalize via empirical quantiles and binary exponents.
6. User requests automatic local subdivision of overloaded bins. Preserve million-element example and recursive counts in 02-adaptive-partition.md. Target n/p, tolerance slider 0-50%, cores 2-64. Local profiles, automatic strategy selection, depth and economic stopping, overdecomposition.
7. User explicitly requests simultaneous linear and logarithmic bins, not merely choosing one. Construct both in one profiling scan once bounds are known; union boundaries and exact counts; example [1,100], B=4,6,8,10,12,14,16. Compare CV and cost J. Private histograms, SIMD, prefix sums, work stealing, cache.
8. User asks potential gain. Compare sqrt with p^.7, p^.85, p^.95 and ideal; overhead slider 0-20%, alpha .5-1, cores 2-64. Target alpha>.85 and imbalance below 5% as unvalidated research objectives.
9. User asks GPU. GPU profile, CPU metadata orchestration, local CPU/GPU assignment, resident data preferred. Bandwidth examples 80,300,1000,3000 GB/s. PCIe model and sliders in simulator. Compare CUB and Onesweep. Hardware-aware cost model.
10. User requests repository, tests and permanent development structure. Name RALPS, Recursive Adaptive Linear-Logarithmic Parallel Sort. Rust/Rayon, CUDA, Python/Matplotlib, Criterion, Proptest, GitHub Actions proposed. Preserve all research prospects and estimates, not just selected ones. Import Forge and MySkills standards; one agent per PR, no force push, no AI attribution, no sprints. MySkills access unresolved.
11. P09.1 found no NVIDIA device on the development laptop. The owner chose wgpu over Vulkan on its Intel UHD Graphics for the GPU tasks (2026-12-23). CUDA, CUB and Onesweep remain prospects.

## Evidence boundary
Illustrative examples and analytical models are not empirical evidence.
