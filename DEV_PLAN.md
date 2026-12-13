# Development plan
1. Formalize ordering and partition invariants.
2. Implement sequential Rust reference and differential tests.
3. Implement simultaneous linear/logarithmic union histogram with exact counts.
4. Recursively refine overloaded bins; stop on constants, no progress, depth or cost limit.
5. Parallel CPU scatter via prefix sums and independent local sorts; dynamic scheduling.
6. SIMD/cache optimization.
7. CUDA backend and CUB baseline.
8. CPU/GPU cost model including transfers.
9. Reproducible benchmarks and ablation.
Each stage requires passing tests, documented measurements and reviewed PR before completion.
