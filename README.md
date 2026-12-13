# RALPS

**Recursive Adaptive Linear-Logarithmic Parallel Sort**

A research project exploring distribution-aware parallel sorting of fixed-width numeric data on CPUs and GPUs.

**Status:** research and prototype bootstrap. Rust is the selected primary language. Performance estimates below are analytical scenarios, not measured RALPS results.

## Research question

Can simultaneous linear and logarithmic profiling, recursive load balancing and ordered direct placement reduce sorting time across both uniform and highly skewed distributions, without a comparative merge?

RALPS investigates the cost of profiling, memory movement and load imbalance against established parallel radix and sample sorting methods. Novelty and superiority remain to be demonstrated.

## Algorithm

1. Determine numeric bounds and construct linear and logarithmic grids.
2. Count the exact union histogram in a single profiling scan once bounds are known.
3. Identify overloaded intervals using target occupancy and estimated processing cost.
4. Recursively refine those intervals using local profiles, quantiles or radix fallback.
5. Compute prefix sums and scatter keys into disjoint ordered ranges.
6. Sort leaves independently using suitable CPU or GPU backends.
7. Concatenate ordered leaves without a comparative merge.

```mermaid
flowchart TD
 A[Numeric keys] --> B[Bounds and local profile]
 B --> C[Linear and logarithmic boundaries]
 C --> D[Exact union histogram]
 D --> E{Refinement profitable?}
 E -->|Yes| F[Prefix sums and scatter]
 F --> B
 E -->|No| G[Independent leaf sort]
 G --> H[Ordered output]
```

### Mathematical model

For positive bounds $a,b$ and $B$ bins:

- Linear boundaries: $l_i=a+(b-a)i/B$.
- Geometric boundaries: $g_i=a(b/a)^{i/B}$.
- Sorted union of both grids: at most $2B-1$ intervals when endpoints coincide.
- Log-uniform CDF: $F(x)=\ln(x/a)/\ln(b/a)$.
- Target occupancy: $C=n/(kp)$, where $p$ is the worker count and $k$ is an overdecomposition factor.
- Refine when occupancy exceeds $(1+\epsilon)C$ and the predicted benefit exceeds the cost.

Independent marginal histograms do not generally determine exact union counts. Bounds reduction, duplicate boundaries, signed values, zeros, overflow and floating-point total ordering must be handled explicitly.

Termination is guaranteed by bounded depth, no-progress detection and a correct fallback sort. Correctness requires permutation preservation, disjoint ordered intervals and sorted leaves.

### Example: recursive load balancing

For one million keys and eight workers, illustrative bin populations are 50k, 80k, 70k, 480k, 170k, 60k, 50k and 40k. The 480k interval can be refined into 110k, 250k, 80k and 40k, then the 250k interval into 80k, 90k and 80k. The 170k interval also needs refinement. These are illustrative counts, not measured results.

## Performance prospects

Define speedup $S(p)=T(1)/T(p)$ and efficiency $E(p)=S(p)/p$. The power-law scenario $S=p^\alpha$ is a modeling tool, not a universal scaling law.

| Workers | Square root | alpha=.7 | alpha=.85 | alpha=.95 | Ideal |
|---:|---:|---:|---:|---:|---:|
| 4 | 2.00 | 2.64 | 3.25 | 3.73 | 4 |
| 8 | 2.83 | 4.29 | 5.86 | 7.21 | 8 |
| 16 | 4.00 | 6.96 | 10.56 | 13.93 | 16 |
| 32 | 5.66 | 11.31 | 19.03 | 26.91 | 32 |
| 64 | 8.00 | 18.38 | 34.30 | 51.98 | 64 |

Overhead scenario: $S=1/(p^{-\alpha}+h)$. Compare against Amdahl scaling and absolute wall time. Research targets include alpha above .85 before saturation and low load imbalance; neither is established.

### CPU/GPU bandwidth model

For 100 million 64-bit keys, six read/write passes, CPU bandwidth 80 GB/s, GPU bandwidth 1000 GB/s and PCIe bandwidth 25 GB/s:

| Scenario | Idealized time | Relative to CPU model |
|---|---:|---:|
| CPU | 120 ms | 1x |
| GPU resident | 9.6 ms | 12.5x |
| GPU with round trip | 73.6 ms | 1.63x |

These are bandwidth-only estimates, excluding compute, launch latency, allocations and contention.

## Technology and architecture

| Component | Technology | Status |
|---|---|---|
| Core | Rust | Selected; reference baseline only |
| CPU | Rayon, SIMD, private histograms, work stealing | Planned |
| GPU | CUDA, scans, coalesced scatter | Planned |
| Routing | Hardware-aware cost model | Planned |
| Validation | Rust tests, Proptest, Criterion | Initial tests only |
| Analysis | Python, SVG plots, HTML simulator; NumPy/Matplotlib proposed | Analytical scripts available |

Proposed Cargo workspace: ralps-core, ralps-cpu, ralps-gpu, ralps-bench. Not yet created.

## Reproduce the analytical experiments

Prerequisites: Rust/Cargo, Python 3, optionally Make. No CUDA installation is needed for the analytical scripts.

```bash
git clone https://github.com/guillaumeboileaupro/RALPS.git
cd RALPS
# While the research bootstrap PR is open:
git switch chore/research-bootstrap
cargo test
python3 -m unittest discover -s experiments
python3 experiments/models.py
python3 experiments/extra_scenarios.py
python3 experiments/plot_models.py
```

Open [the HTML simulator](experiments/simulator.html) locally to vary cores, alpha, overhead, bins, tolerance, data size, bandwidth, passes and GPU residency; export estimates as JSON. Plot generation writes SVGs under experiments/plots. The commands have not been verified in this repository session.

## Experimental validation

Compare Rust standard sort, parallel radix, IPS4o, SampleSort, CUB and Onesweep where available. Use identical seeded inputs and ordering semantics. Validate sortedness, permutation, histogram counts, termination, duplicates and numeric edge cases.

The [test matrix](experiments/test_matrix.json) includes 13 distributions, six numeric types, eight variants, seven sizes from 1,000 to one billion keys (subject to memory), seven CPU configurations and five seeds. Measure wall time, throughput, speedup, efficiency, memory, bandwidth, imbalance, profiling, scatter, local sorting and transfer costs. Ablate linear-only, logarithmic-only, hybrid, recursion, scheduling, SIMD and routing. Report negative results and raw data.

## Development roadmap

| Phase | Deliverable |
|---|---|
| P01 | Research specification and literature comparison |
| P02 | Rust sequential reference |
| P03 | Distribution generators and test harness |
| P04 | Linear and logarithmic histograms |
| P05 | Simultaneous union partition |
| P06 | Recursive local profiling |
| P07 | Parallel CPU with Rayon |
| P08 | SIMD and cache optimization |
| P09 | CUDA backend |
| P10 | Hybrid CPU/GPU routing |
| P11 | Comparative tests and benchmarks |
| P12 | Reproducible scientific report |

Development proceeds through reviewed PRs, one agent per PR. No force pushes. No automatic worktrees; any authorized temporary worktree must be checked for unsaved work and removed after its PR is merged or abandoned. No hooks are added by this README update.

## Research documentation

- [01-mathematics](docs/research/01-mathematics.md)
- [02-adaptive-partition](docs/research/02-adaptive-partition.md)
- [03-cpu](docs/research/03-cpu.md)
- [04-gpu](docs/research/04-gpu.md)
- [05-performance-model](docs/research/05-performance-model.md)
- [06-validation](docs/research/06-validation.md)
- [07-experiment-register](docs/research/07-experiment-register.md)
- [08-prospects-and-decisions](docs/research/08-prospects-and-decisions.md)
- [09-design-history](docs/research/09-design-history.md)
- [10-architecture](docs/research/10-architecture.md)

Additional entry points: [algorithm specification](ALGORITHM.md), [benchmark protocol](BENCHMARKS.md), [research index](RESEARCH.md), [development plan](DEV_PLAN.md), [task list](TODO.md), [agent rules](AGENTS.md), [experiment instructions](experiments/README.md).

## Current evidence

The repository contains research documentation, analytical estimators, an interactive simulator, chart generation, model tests and a Rust reference sort. The RALPS engine, CPU/GPU benchmarks and measured speedups are not yet available. No license has been selected in this update.
