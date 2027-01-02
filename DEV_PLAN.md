# RALPS development plan

## Remaining work estimate - 2026-12-24

Provisional estimate of cumulative active agent work, as of 2026-12-24; not measured, excluding CI wait, hardware access, long computations and external approvals. The breakdown groups existing work; it neither starts new features nor changes task status or evidence.

| Existing phase | Active agent time |
| --- | ---: |
| P09 - GPU (wgpu) | 3-4 h |
| P10 - Hybrid CPU/GPU | 1-1.5 h |
| P11 - Benchmarks | 1-1.5 h |
| P12 - Scientific report | 1 h |
| Total | 6-8 h |

79 of 82 top-level tasks are checked in the current TODO; the open tasks are P15.1 to P15.3, not estimated. These are updated agent-work estimates, not replacements for the initial provisional phase estimates below. The normative phase dependencies and completion checks remain unchanged. Actual device and transfer-inclusive measurements require the Intel UHD Graphics or another supported real GPU; software emulation is not hardware evidence.

Task status and evidence are in [TODO.md](TODO.md). One agent per PR. No sprints. Initial estimates are provisional.

## Roadmap

An arrow goes from a prerequisite phase to the phase that needs it. A phase can start when all its
prerequisites are complete, so phases without a path between them can run in parallel.

```mermaid
flowchart TD
    P01["P01 - Formalization<br/>done"]:::done
    P02["P02 - Workspace<br/>done"]:::done
    P03["P03 - Generators<br/>done"]:::done
    P04["P04 - Profiling<br/>done"]:::done
    P05["P05 - Scatter<br/>done"]:::done
    P06["P06 - Recursion<br/>done"]:::done
    P07["P07 - CPU<br/>done"]:::done
    P08["P08 - SIMD<br/>done"]:::done
    P09["P09 - GPU<br/>done"]:::done
    P10["P10 - Hybrid<br/>done"]:::done
    P11["P11 - Benchmarks<br/>done"]:::done
    P12["P12 - Report<br/>done"]:::done
    P13["P13 - Remedies<br/>done"]:::done
    P14["P14 - Samplesort<br/>done"]:::done
    P15["P15 - Equality buckets<br/>not started"]:::open
    P01 --> P02
    P02 --> P03
    P03 --> P04
    P04 --> P05
    P05 --> P06
    P06 --> P07
    P07 --> P08
    P05 --> P09
    P07 --> P10
    P09 --> P10
    P03 --> P11
    P08 --> P11
    P10 --> P11
    P11 --> P12
    P12 --> P13
    P13 --> P14
    P14 --> P15
    classDef done fill:#d4edda,stroke:#1e7e34,color:#000
    classDef active fill:#cce5ff,stroke:#004085,color:#000
    classDef suspended fill:#fff3cd,stroke:#b8860b,color:#000
    classDef open fill:#f5f5f5,stroke:#6c757d,color:#000
```

| Status | Color | Meaning |
| --- | --- | --- |
| done | green | Every box of the phase is checked in TODO.md. |
| in progress | blue | Some boxes are checked and every prerequisite is complete. |
| suspended | yellow | Some boxes are checked, but a prerequisite is not complete. No new task can start. |
| not started | gray | No box is checked. |

The `Dependencies:` line of each phase is authoritative. `python3 scripts/phase_guard.py` checks in CI that the
diagram, its statuses and TODO.md match these lines, and that no task starts before its prerequisites.

P04 depends on P03 because reproducible distributions are needed to validate adaptive profiling. This rule was
added after P04.1 to P04.4 were done. Their evidence stays valid. P04.5 and later tasks require P03.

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

Dependencies: P03. Target: crates/ralps-core. Estimate: 2 hours.

### P04.1 Reduce bounds

- Scope: Reduce bounds within crates/ralps-core.
- Prerequisite: P03 evidence reviewed.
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

### P06.7 Assemble the sequential recursion

- Scope: Assemble the sequential recursion within crates/ralps-core. Added after P06.6, because the recursion existed only in tests and no P07 task covers it.
- Prerequisite: P06.6 evidence reviewed.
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
- Prerequisite: P08.4 and P08.6 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P08.6 Score small nodes with their real workers

- Scope: Score each node with the number of workers that will process it, within crates/ralps-core and crates/ralps-cpu.
- Prerequisite: P08.3 evidence reviewed. Do this task before P08.5, so that P08.5 measures the corrected score.
- Reason: added after P08.1, which found that the score divides the cost of a small node by workers that do not process it.
- Implementation: isolate the smallest testable contract; the output must stay the same, and the splits must not depend on scheduling.
- Verification: test a node processed by one worker and a node split by all workers; compare numeric outputs with the oracle; measure again the inputs of P08.1.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P09 - GPU

Dependencies: P05. Target: crates/ralps-gpu. Estimate: 9 hours.

Backend: wgpu over Vulkan, on the Intel UHD Graphics of the development laptop. P09.1 found no NVIDIA device, so on
2026-12-23 the owner chose wgpu for the tasks after P09.1. The keys are u64 in the shaders, which needs the wgpu
feature `SHADER_INT64`. A result on a software adapter such as llvmpipe is CI or simulated evidence, never a hardware
result. CUDA, CUB and Onesweep remain prospects for a machine with an NVIDIA device, where `cuda_check` exits with
status 0.

### P09.1 Verify CUDA toolchain

- Scope: Verify CUDA toolchain within crates/ralps-gpu.
- Prerequisite: P05 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P09.2 Verify wgpu adapter

- Scope: Verify wgpu adapter within crates/ralps-gpu: select an adapter with `SHADER_INT64`, report its name, type,
  backend and buffer limits, and tell a hardware adapter from a software one.
- Prerequisite: P09.1 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P09.3 Implement device bounds and histograms

- Scope: Implement device bounds and histograms within crates/ralps-gpu.
- Prerequisite: P09.2 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P09.4 Implement scans and scatter

- Scope: Implement scans and scatter within crates/ralps-gpu.
- Prerequisite: P09.3 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P09.5 Implement leaf sorting

- Scope: Implement leaf sorting within crates/ralps-gpu.
- Prerequisite: P09.4 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P09.6 Test device bitwise equivalence

- Scope: Test device bitwise equivalence within crates/ralps-gpu.
- Prerequisite: P09.5 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P09.7 Compare CPU baselines

- Scope: Compare the GPU sort with the CPU backend and the standard sort on the same laptop within crates/ralps-gpu.
- Prerequisite: P09.6 evidence reviewed.
- Implementation: isolate the smallest testable contract; preserve the reference implementation and document configuration.
- Verification: add a positive case and a boundary or failure case specific to this contract; compare numeric outputs against an independent oracle where applicable.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P10 - Hybrid

Dependencies: P07 P09. Target: crates/ralps-gpu. Estimate: 6 hours.

On the integrated GPU of the development laptop, device memory is system memory. P10.2 measures the copies to and from
GPU buffers and the cost of a submission, and P10.3 checks the buffer limits of the adapter in place of VRAM.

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

## P13 - Remedies

Dependencies: P12. Target: crates/ralps-cpu, crates/ralps-core, crates/ralps-gpu and crates/ralps-bench. Estimate: not estimated.

The tasks test the remedies proposed by the [negative results](docs/research/30-negative-results.md) of P12.2. None of them is required for the result of P12; each may come out negative.

### P13.1 Detect presorted input

- Scope: Check in one pass, before the first split, whether a block is already sorted or reverse sorted, and finish it without a split (a reverse block is reversed). Target: crates/ralps-cpu.
- Prerequisite: P12 evidence reviewed.
- Reason: N4 of the negative results: on sorted keys at 10,000,000 keys, 12 workers are 13 times slower than `std`, which detects the order.
- Implementation: keep the earlier path behind the configuration, so that before and after run from one commit.
- Verification: a sorted, a reverse, an almost sorted (one swap) and a random block, with the output equal to `reference_sort`; the scaling matrix of sorted and reverse inputs before and after.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P13.2 Call the standard sort below a measured size

- Scope: Sort a block below a threshold with `std` instead of splitting it, with the threshold taken from the scaling matrix and recorded in the configuration. Target: crates/ralps-cpu.
- Prerequisite: P13.1 evidence reviewed.
- Reason: N4 of the negative results: from 1,000 to 100,000 keys no sorter of the project beats `std` (0 of 234 cells).
- Implementation: keep the earlier path behind the configuration, so that before and after run from one commit.
- Verification: blocks just below, at and above the threshold, and the speedup over `std` from 1,000 to 1,000,000 keys before and after.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P13.3 Add sampled splitters as a candidate grid

- Scope: Offer the grid of sampled splitters as a third candidate next to the union grid, chosen per node by the same score. Target: crates/ralps-core.
- Prerequisite: P13.2 evidence reviewed.
- Reason: N1 of the negative results: sampled splitters are fastest on 14 of 26 inputs, the union grid on 3.
- Implementation: keep the earlier path behind the configuration, so that before and after run from one commit.
- Verification: the matched ablation of P11.3 with the new candidate, including the repeated keys where sampled splitters lose, and the correctness matrix.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P13.4 Split cells just above the GPU leaf capacity with a small grid

- Scope: Split a cell slightly above the leaf capacity of the device with a small grid, or sort it in global memory, instead of a whole union grid. Target: crates/ralps-gpu.
- Prerequisite: P13.3 evidence reviewed.
- Reason: N5 of the negative results: from 1,048,576 keys a second level of the recursion multiplies the GPU submissions by about 80.
- Implementation: keep the earlier path behind the configuration, so that before and after run from one commit.
- Verification: the GPU crossover of P10.5 at 1,000,000 and 1,048,576 keys before and after, with the outputs equal to `reference_sort`; NOT RUN without the Intel UHD or another supported GPU.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P13.5 Measure the remedies again

- Scope: Rerun the scaling matrix, the matched ablation, the raw timings with intervals and the GPU crossover with the remedies, and update the negative results, the claim review and the raw manifest. Target: crates/ralps-bench.
- Prerequisite: P13.4 evidence reviewed.
- Reason: the remedies of P13.1 to P13.4 are measured only by their own task.
- Implementation: keep the earlier path behind the configuration, so that before and after run from one commit.
- Verification: every speedup with its interval and verdict, from one run, against the earlier run, and every check of `experiments` at 0 problems.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P13.6 Compare with a parallel standard sort

- Scope: Add `par_sort_unstable_by` of Rayon with `SortKey::total_order` as a baseline of the scaling matrix and of the raw timings with intervals, with the same pool sizes as the parallel recursion, and report the speedup of RALPS over it. Target: crates/ralps-bench.
- Prerequisite: P13.5 evidence reviewed.
- Reason: every win of RALPS is measured against the sequential `std` sort; a parallel standard sort on the same 12 workers was never measured, so the wins may not survive a fair baseline.
- Implementation: keep the earlier sorters and their output, so that the new baseline runs from one commit beside them.
- Verification: the output of the baseline equal to `reference_sort` bit for bit, every speedup of RALPS over it with its interval and verdict, and every check of `experiments` at 0 problems.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P14 - Samplesort

Dependencies: P13. Target: crates/ralps-cpu and crates/ralps-bench. Estimate: not estimated.

The union grid of RALPS is slower than sampled splitters (P13.3) and was never measured against a parallel standard sort. A prototype outside the repository, a parallel samplesort with 255 splitters in an implicit tree, a classification without branches, the disjoint scatter of RALPS and a standard sort per bucket, sorted spread inputs 1.1 to 1.5 times faster than `par_sort_unstable` of Rayon, on a loaded machine. The phase replaces the union grid by this method and measures it; it may come out negative.

### P14.1 Add a parallel samplesort

- Scope: Add a parallel samplesort to ralps-cpu: splitters drawn from a sample, a classification without branches, private histograms, the disjoint scatter into exclusive output slices, a standard sort per bucket and a recursion on oversized buckets, with the presorted detection of P13.1 and the standard sort below the size of P13.2. Target: crates/ralps-cpu.
- Prerequisite: P13 evidence reviewed.
- Reason: the prototype lost to Rayon on sorted and reversed input, which the detection of P13.1 handles.
- Implementation: no `unsafe`; keep the recursion of RALPS and its output, so that both sorters run from one commit.
- Verification: the output equal to `reference_sort` bit for bit on every distribution, with equal splitters, a single distinct key and `NaN` and signed zeros for `f64`.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P14.2 Check the samplesort on the correctness matrix

- Scope: Run the samplesort on every cell of the correctness matrix and on the adversarial inputs of the earlier tasks. Target: crates/ralps-bench.
- Prerequisite: P14.1 evidence reviewed.
- Reason: the prototype was checked only against `sort_unstable` on 7 distributions.
- Implementation: make the samplesort a sorter of the existing matrix rather than a new harness.
- Verification: every cell equal to `reference_sort` bit for bit, and mutants of the classification and of the scatter killed.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P14.3 Measure the samplesort against the standard sorts

- Scope: Measure the samplesort against `sort_unstable`, `par_sort_unstable` of Rayon and the recursion of RALPS, with intervals and verdicts, on the scaling matrix and the raw timings. Target: crates/ralps-bench.
- Prerequisite: P14.2 evidence reviewed.
- Reason: the prototype was measured once, on a loaded machine, without intervals.
- Implementation: discard and redo any run disturbed by another load, and record the discarded runs.
- Verification: every speedup with its interval and verdict, and every check of `experiments` at 0 problems.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.

## P15 - Equality buckets

Dependencies: P14. Target: crates/ralps-cpu and crates/ralps-bench. Estimate: not estimated.

The samplesort of P14 ties with Rayon on spread keys at 10,000,000 keys, but reaches only 0.33 to 0.38 of it on duplicate keys and 0.52 to 0.61 on clusters (P14.3). It has no equality buckets, so it keeps splitting and sorting blocks of equal keys. At 100,000 keys it never splits, because the remedies send every block of at most 100,000 keys to `std`, a size that P13.2 measured for the union grid and not for the samplesort. The phase adds equality buckets, measures a threshold for the samplesort and measures it again; it may come out negative.

### P15.1 Add equality buckets to the samplesort

- Scope: When a splitter repeats in the sample, give the keys equal to it a bucket of their own, which is neither sorted nor split again, in the classification and the scatter of the samplesort. Target: crates/ralps-cpu.
- Prerequisite: P14 evidence reviewed.
- Reason: on duplicate keys at 10,000,000 keys the samplesort is 86.1 ms against 28.5 ms for Rayon (P14.3).
- Implementation: no `unsafe`; keep the output and the statistics of the samplesort, and count the equality buckets.
- Verification: the output equal to `reference_sort` bit for bit on every distribution, with few distinct keys, one heavy key, `NaN` payloads and signed zeros for `f64`; the samplesort cells of the correctness matrix pass; mutants of the equality test killed.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P15.2 Measure a standard threshold for the samplesort

- Scope: Measure the size below which one call of `std` is faster than the samplesort, as P13.2 did for the union grid, and give the samplesort its own threshold instead of `MEASURED_STANDARD_MAX_KEYS`. Target: crates/ralps-cpu and crates/ralps-bench.
- Prerequisite: P15.1 evidence reviewed.
- Reason: with the remedies on, the samplesort never splits a block of 100,000 keys, and is 0.29 to 0.56 of Rayon there (P14.3).
- Implementation: a sweep of sizes with the intervals of `uncertainty`, under `--max-other-load`; keep the threshold of the union grid for the recursion.
- Verification: the measured threshold with its interval, and the samplesort faster than or undecided against `std` just above it.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

### P15.3 Measure the samplesort again against the standard sorts

- Scope: Measure the samplesort with equality buckets and its threshold against `sort_unstable`, `par_sort_unstable` of Rayon and the recursion of RALPS, with intervals and verdicts, on the scaling matrix and the raw timings, as P14.3 did. Target: crates/ralps-bench.
- Prerequisite: P15.2 evidence reviewed.
- Reason: P14.3 is the baseline to compare with; a gain on repeated keys must not cost the spread keys.
- Implementation: the runs of P14.3 with `--max-other-load 20`; record the discarded attempts and the disturbed inputs.
- Verification: every speedup with its interval and verdict, the verdicts of P14.3 beside them, and every check of `experiments` at 0 problems.
- Evidence: changed files, requirement mapping, exact commands, exit status, raw output and unresolved limitations.
- Stop: do not advance if the contract fails, evidence is missing or hardware is unavailable.

Phase gate: all task evidence reviewed; applicable checks pass; PR and worktree cleanup recorded.
