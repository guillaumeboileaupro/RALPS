# Development plan
Target workspace: ralps-core, ralps-cpu, ralps-gpu, ralps-bench. Existing single crate is a baseline.
| Phase | Depends on | Deliverable | Exit evidence | Hours |
|---|---|---|---|---:|
| P01 | none | Specification and literature | R01-R14 reviewed | 1 |
| P02 | P01 | Workspace and reference | Six types tested | 1 |
| P03 | P02 | Seeded generators | Repeatable hashes | 2 |
| P04 | P02 | Dual histograms | Exact oracle counts | 2 |
| P05 | P04 | Union and scatter | Permutation properties | 3 |
| P06 | P05 | Recursion | Skew and termination tests | 4 |
| P07 | P06 | Rayon | Race-free offsets and scaling | 4 |
| P08 | P07 | SIMD/cache | Scalar equivalence and ablation | 6 |
| P09 | P05 | CUDA | Device oracle and CUB | 8 |
| P10 | P07,P09 | Router | Transfer-inclusive comparison | 6 |
| P11 | P03,P08,P10 | Benchmarks | Raw results | 6 |
| P12 | P11 | Scientific report | Reproducible plots | 4 |
47 agent-hours initial estimate, 47-65 realistic, 90 pessimistic. Estimates are not measured. Each phase requires reviewed PR, evidence and cleanup.
```mermaid
flowchart LR
 P01-->P02-->P04-->P05-->P06-->P07-->P08-->P11-->P12
 P02-->P03-->P11
 P05-->P09-->P10-->P11
 P07-->P10
```
