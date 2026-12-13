# Architecture and development prospects
Reconstructed from the December 12 discussion.
```mermaid
flowchart TD
 A[Numeric input] --> B[Bounds and local profile]
 B --> C[Linear and logarithmic grids]
 C --> D[Exact union histogram]
 D --> E{Overloaded and profitable?}
 E -->|Yes| F[Prefix sums and scatter]
 F --> B
 E -->|No| G[Independent leaf sort]
 G --> H[Ordered output without comparative merge]
```
```mermaid
flowchart TD
 A[Input and hardware profile] --> B{Cost and residency}
 B --> C[CPU Rayon SIMD]
 B --> D[GPU CUDA histogram scan scatter]
 C --> E[Ordered leaves]
 D --> E
 E --> F[Output]
```
## P01-P12 development roadmap (reconstructed)
| Phase | Deliverable | Completion evidence |
|---|---|---|
| P01 | Research specification and literature comparison | Explicit hypotheses and baselines |
| P02 | Rust sequential reference | Differential correctness |
| P03 | Distribution generators and test harness | Reproducible seeded inputs |
| P04 | Linear and logarithmic histograms | Exact counts and boundary tests |
| P05 | Simultaneous union partition | Permutation and ordered intervals |
| P06 | Recursive local profiling | Termination and skew tests |
| P07 | Parallel CPU with Rayon | Scaling and race-free scatter |
| P08 | SIMD and cache optimization | Measured ablation |
| P09 | CUDA backend | GPU correctness and CUB comparison |
| P10 | Hybrid CPU/GPU routing | Resident and transfer-inclusive timings |
| P11 | Criterion and Proptest evaluation | Raw results and statistical dispersion |
| P12 | Python/Matplotlib scientific report | Reproducible plots and conclusions |
No empirical benchmark was executed in the original discussion. Phase labels are a reconstruction, not verbatim recovered text.
