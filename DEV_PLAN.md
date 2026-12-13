# RALPS development plan

All tasks pending verification. One agent per PR. No sprints. Initial estimates are provisional.

```mermaid
flowchart LR
 P01-->P02-->P04-->P05-->P06-->P07-->P08-->P11-->P12
 P02-->P03-->P11
 P05-->P09-->P10-->P11
 P07-->P10
```

## P01 - Formalization

Dependencies: none. Target: METHOD.md. Estimate: 1 hours.

### P01.1 Define total order and bit preservation

- Scope: Define total order and bit preservation within METHOD.md.
- Prerequisite: none evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P01.2 Prove exact union membership

- Scope: Prove exact union membership within METHOD.md.
- Prerequisite: P01.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P01.3 Prove scatter disjointness

- Scope: Prove scatter disjointness within METHOD.md.
- Prerequisite: P01.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P01.4 Prove recursive termination

- Scope: Prove recursive termination within METHOD.md.
- Prerequisite: P01.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P01.5 Derive work/span and traffic bounds

- Scope: Derive work/span and traffic bounds within METHOD.md.
- Prerequisite: P01.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P01.6 Review radix/sample sort prior art

- Scope: Review radix/sample sort prior art within METHOD.md.
- Prerequisite: P01.5 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P02 - Workspace

Dependencies: P01. Target: Cargo.toml. Estimate: 1 hours.

### P02.1 Create core CPU GPU bench crates

- Scope: Create core CPU GPU bench crates within Cargo.toml.
- Prerequisite: P01 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P02.2 Define typed config and errors

- Scope: Define typed config and errors within Cargo.toml.
- Prerequisite: P02.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P02.3 Implement six-type oracle

- Scope: Implement six-type oracle within Cargo.toml.
- Prerequisite: P02.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P02.4 Test empty singleton and extrema

- Scope: Test empty singleton and extrema within Cargo.toml.
- Prerequisite: P02.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P02.5 Test NaN payloads and signed zero

- Scope: Test NaN payloads and signed zero within Cargo.toml.
- Prerequisite: P02.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P03 - Generators

Dependencies: P02. Target: crates/ralps-bench. Estimate: 2 hours.

### P03.1 Implement seeded uniform and log-uniform

- Scope: Implement seeded uniform and log-uniform within crates/ralps-bench.
- Prerequisite: P02 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P03.2 Implement normal and lognormal

- Scope: Implement normal and lognormal within crates/ralps-bench.
- Prerequisite: P03.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P03.3 Implement exponential Pareto Zipf

- Scope: Implement exponential Pareto Zipf within crates/ralps-bench.
- Prerequisite: P03.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P03.4 Implement multimodal duplicates constant

- Scope: Implement multimodal duplicates constant within crates/ralps-bench.
- Prerequisite: P03.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P03.5 Implement sorted reverse narrow clusters

- Scope: Implement sorted reverse narrow clusters within crates/ralps-bench.
- Prerequisite: P03.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P03.6 Hash inputs and record manifest

- Scope: Hash inputs and record manifest within crates/ralps-bench.
- Prerequisite: P03.5 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P04 - Profiling

Dependencies: P02. Target: crates/ralps-core. Estimate: 2 hours.

### P04.1 Reduce bounds

- Scope: Reduce bounds within crates/ralps-core.
- Prerequisite: P02 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P04.2 Construct widened linear grid

- Scope: Construct widened linear grid within crates/ralps-core.
- Prerequisite: P04.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P04.3 Construct geometric grid and signed regions

- Scope: Construct geometric grid and signed regions within crates/ralps-core.
- Prerequisite: P04.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P04.4 Deduplicate rounded boundaries

- Scope: Deduplicate rounded boundaries within crates/ralps-core.
- Prerequisite: P04.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P04.5 Implement exact union counts

- Scope: Implement exact union counts within crates/ralps-core.
- Prerequisite: P04.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P04.6 Derive both marginals

- Scope: Derive both marginals within crates/ralps-core.
- Prerequisite: P04.5 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P04.7 Test against independent membership oracle

- Scope: Test against independent membership oracle within crates/ralps-core.
- Prerequisite: P04.6 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P05 - Scatter

Dependencies: P04. Target: crates/ralps-core. Estimate: 3 hours.

### P05.1 Implement checked prefix sums

- Scope: Implement checked prefix sums within crates/ralps-core.
- Prerequisite: P04 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P05.2 Reserve per-worker offsets

- Scope: Reserve per-worker offsets within crates/ralps-core.
- Prerequisite: P05.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P05.3 Implement scalar scatter

- Scope: Implement scalar scatter within crates/ralps-core.
- Prerequisite: P05.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P05.4 Test empty and hot bins

- Scope: Test empty and hot bins within crates/ralps-core.
- Prerequisite: P05.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P05.5 Prove bitwise permutation

- Scope: Prove bitwise permutation within crates/ralps-core.
- Prerequisite: P05.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P05.6 Reconcile scratch ownership

- Scope: Reconcile scratch ownership within crates/ralps-core.
- Prerequisite: P05.5 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P06 - Recursion

Dependencies: P05. Target: crates/ralps-core. Estimate: 4 hours.

### P06.1 Define cost score and target load

- Scope: Define cost score and target load within crates/ralps-core.
- Prerequisite: P05 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P06.2 Coalesce contiguous cells

- Scope: Coalesce contiguous cells within crates/ralps-core.
- Prerequisite: P06.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P06.3 Add quantile and radix fallback

- Scope: Add quantile and radix fallback within crates/ralps-core.
- Prerequisite: P06.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P06.4 Guard no progress and constant keys

- Scope: Guard no progress and constant keys within crates/ralps-core.
- Prerequisite: P06.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P06.5 Bound depth and scratch

- Scope: Bound depth and scratch within crates/ralps-core.
- Prerequisite: P06.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P06.6 Test adversarial skew

- Scope: Test adversarial skew within crates/ralps-core.
- Prerequisite: P06.5 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P07 - CPU

Dependencies: P06. Target: crates/ralps-cpu. Estimate: 4 hours.

### P07.1 Create shared Rayon pool

- Scope: Create shared Rayon pool within crates/ralps-cpu.
- Prerequisite: P06 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P07.2 Implement private histograms

- Scope: Implement private histograms within crates/ralps-cpu.
- Prerequisite: P07.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P07.3 Reduce counts deterministically

- Scope: Reduce counts deterministically within crates/ralps-cpu.
- Prerequisite: P07.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P07.4 Schedule independent leaves

- Scope: Schedule independent leaves within crates/ralps-cpu.
- Prerequisite: P07.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P07.5 Audit disjoint writes

- Scope: Audit disjoint writes within crates/ralps-cpu.
- Prerequisite: P07.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P07.6 Measure worker scaling

- Scope: Measure worker scaling within crates/ralps-cpu.
- Prerequisite: P07.5 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P08 - SIMD

Dependencies: P07. Target: crates/ralps-cpu. Estimate: 6 hours.

### P08.1 Profile scalar path

- Scope: Profile scalar path within crates/ralps-cpu.
- Prerequisite: P07 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P08.2 Detect ISA at runtime

- Scope: Detect ISA at runtime within crates/ralps-cpu.
- Prerequisite: P08.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P08.3 Implement optimized membership

- Scope: Implement optimized membership within crates/ralps-cpu.
- Prerequisite: P08.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P08.4 Test scalar equivalence

- Scope: Test scalar equivalence within crates/ralps-cpu.
- Prerequisite: P08.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P08.5 Measure cache NUMA and bandwidth

- Scope: Measure cache NUMA and bandwidth within crates/ralps-cpu.
- Prerequisite: P08.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P09 - GPU

Dependencies: P05. Target: crates/ralps-gpu. Estimate: 8 hours.

### P09.1 Verify CUDA toolchain

- Scope: Verify CUDA toolchain within crates/ralps-gpu.
- Prerequisite: P05 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P09.2 Implement device bounds and histograms

- Scope: Implement device bounds and histograms within crates/ralps-gpu.
- Prerequisite: P09.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P09.3 Implement scans and scatter

- Scope: Implement scans and scatter within crates/ralps-gpu.
- Prerequisite: P09.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P09.4 Implement leaf sorting

- Scope: Implement leaf sorting within crates/ralps-gpu.
- Prerequisite: P09.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P09.5 Test device bitwise equivalence

- Scope: Test device bitwise equivalence within crates/ralps-gpu.
- Prerequisite: P09.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P09.6 Compare CUB

- Scope: Compare CUB within crates/ralps-gpu.
- Prerequisite: P09.5 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P10 - Hybrid

Dependencies: P07 P09. Target: crates/ralps-gpu. Estimate: 6 hours.

### P10.1 Track device residency

- Scope: Track device residency within crates/ralps-gpu.
- Prerequisite: P07 P09 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P10.2 Estimate transfer and launch costs

- Scope: Estimate transfer and launch costs within crates/ralps-gpu.
- Prerequisite: P10.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P10.3 Check VRAM and scratch

- Scope: Check VRAM and scratch within crates/ralps-gpu.
- Prerequisite: P10.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P10.4 Implement routing and fallback

- Scope: Implement routing and fallback within crates/ralps-gpu.
- Prerequisite: P10.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P10.5 Measure crossover

- Scope: Measure crossover within crates/ralps-gpu.
- Prerequisite: P10.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P11 - Benchmarks

Dependencies: P03 P08 P10. Target: crates/ralps-bench. Estimate: 6 hours.

### P11.1 Run correctness matrix

- Scope: Run correctness matrix within crates/ralps-bench.
- Prerequisite: P03 P08 P10 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P11.2 Run distribution and scaling matrix

- Scope: Run distribution and scaling matrix within crates/ralps-bench.
- Prerequisite: P11.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P11.3 Run matched ablations

- Scope: Run matched ablations within crates/ralps-bench.
- Prerequisite: P11.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P11.4 Capture raw timings and hardware

- Scope: Capture raw timings and hardware within crates/ralps-bench.
- Prerequisite: P11.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P11.5 Compute uncertainty

- Scope: Compute uncertainty within crates/ralps-bench.
- Prerequisite: P11.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P12 - Report

Dependencies: P11. Target: docs/research. Estimate: 4 hours.

### P12.1 Reproduce figures

- Scope: Reproduce figures within docs/research.
- Prerequisite: P11 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P12.2 Analyze negative results

- Scope: Analyze negative results within docs/research.
- Prerequisite: P12.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P12.3 Review claims

- Scope: Review claims within docs/research.
- Prerequisite: P12.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P12.4 Publish commands and raw manifests

- Scope: Publish commands and raw manifests within docs/research.
- Prerequisite: P12.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.
