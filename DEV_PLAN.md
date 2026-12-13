# Development plan

All phases pending verification. One agent per PR. Initial estimate 47 hours; not measured. Dependencies: P01->P02; P02->P03/P04; P04->P05->P06->P07->P08; P05->P09; P07/P09->P10; P03/P08/P10->P11->P12.

## P01 - Formalization

Estimate: 1 hours.

### P01.1 - Define six numeric order contracts

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P01.2 - Prove interval coverage and scatter permutation

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P01.3 - Derive termination and complexity bounds

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P01.4 - Review prior art and distinguish novelty hypothesis

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.

## P02 - Rust workspace

Estimate: 1 hours.

### P02.1 - Create four crate boundaries

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P02.2 - Implement six-type reference oracle

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P02.3 - Define config and error types

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P02.4 - Verify formatting and tests

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.

## P03 - Generators

Estimate: 2 hours.

### P03.1 - Implement seeded distributions

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P03.2 - Define integer rounding and float special cases

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P03.3 - Record input hashes and manifests

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P03.4 - Test reproducibility

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.

## P04 - Dual grids

Estimate: 2 hours.

### P04.1 - Implement widened linear boundaries

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P04.2 - Implement signed geometric regions

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P04.3 - Deduplicate rounded boundaries

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P04.4 - Count exact union and derive marginals

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P04.5 - Compare with independent oracle

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.

## P05 - Scatter

Estimate: 3 hours.

### P05.1 - Implement checked prefix sums

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P05.2 - Reserve worker ranges

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P05.3 - Implement scalar scatter

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P05.4 - Prove permutation and ordered ranges

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P05.5 - Track scratch ownership

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.

## P06 - Recursion

Estimate: 4 hours.

### P06.1 - Implement local bounds and profiles

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P06.2 - Score contiguous candidates

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P06.3 - Implement overload and no-progress checks

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P06.4 - Implement depth and cost fallback

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P06.5 - Test adversarial skew

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.

## P07 - CPU

Estimate: 4 hours.

### P07.1 - Implement Rayon private counts

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P07.2 - Reduce deterministically

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P07.3 - Schedule independent leaves

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P07.4 - Stress disjoint scatter

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P07.5 - Measure scaling

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.

## P08 - Optimization

Estimate: 6 hours.

### P08.1 - Profile scalar bottlenecks

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P08.2 - Add runtime SIMD dispatch

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P08.3 - Verify scalar equivalence

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P08.4 - Measure cache and NUMA

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P08.5 - Ablate optimizations

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.

## P09 - GPU

Estimate: 8 hours.

### P09.1 - Verify CUDA toolchain

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P09.2 - Implement block histograms

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P09.3 - Implement scans and scatter

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P09.4 - Implement leaf ordering

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P09.5 - Validate on device against CPU

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P09.6 - Compare CUB

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.

## P10 - Hybrid

Estimate: 6 hours.

### P10.1 - Model transfer and launch cost

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P10.2 - Track residency and VRAM

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P10.3 - Implement router

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P10.4 - Test fallback and capacity

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P10.5 - Measure transfer-inclusive crossover

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.

## P11 - Experiments

Estimate: 6 hours.

### P11.1 - Run distribution matrix

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P11.2 - Run scaling matrix

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P11.3 - Run matched ablations

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P11.4 - Capture raw results and failures

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P11.5 - Compute uncertainty

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.

## P12 - Report

Estimate: 4 hours.

### P12.1 - Reproduce figures from raw data

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P12.2 - Analyze negative results

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P12.3 - Review claims against evidence

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

### P12.4 - Publish reproducibility instructions

Deliverable: versioned implementation or specification for this task.
Verification: independent review of the relevant contract, targeted tests where executable, exact commands and evidence in PR.
Stop condition: no unresolved correctness failure; unavailable prerequisites explicitly block completion.

Phase exit: all listed tasks have evidence, applicable quality gates pass, documentation and TODO updated.
