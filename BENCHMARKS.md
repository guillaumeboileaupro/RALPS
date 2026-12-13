# Benchmark protocol
Compare Rust standard sort, parallel radix, IPS4o, SampleSort, CUB and Onesweep where available. Use identical input bytes and ordering. Record unavailable baselines.
Sizes 1k to 1B by powers of ten subject to memory; workers 1,2,4,8,16,32,64 subject to hardware. Uniform, log-uniform, normal, lognormal, exponential, Pareto, Zipf, multimodal, duplicates, constant, sorted, reverse and narrow clusters. Fixed seeds.
Proposed protocol: three warmups, ten measured repetitions, randomized order. Generate outside timed region, hash inputs, synchronize GPU before stopping timer. Validate every output outside timing. Report median, IQR and confidence intervals. Separate allocation-inclusive, kernel-only, resident and transfer-inclusive timings.
Record commit, compiler, flags, OS, CPU topology, RAM, GPU, VRAM, driver, seed, dtype, n, worker count, repetition, elapsed_ns, peak_bytes, validity. Record phase times, bandwidth, load CV, maximum load, depth, passes and energy if available.
Ablate linear, log, union, recursion, scheduling, SIMD and routing independently. Report negative results. Correctness is mandatory; outperforming competitors is not a completion condition.
