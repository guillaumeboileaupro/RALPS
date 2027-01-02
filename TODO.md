# Detailed execution checklist

## Status - 2026-12-30

79 of 82 top-level tasks are checked on main, and the roadmap marks P01-P14 done. P13 adds the 5 remedies proposed by the negative results; P13.1 (presorted input), P13.2 (standard sort below a measured size) and P13.4 (GPU global leaves) are done, P13.5 measured them together, and P13.3 (sampled splitters as a candidate) was measured as a negative result. P13.6 measured the parallel sort of Rayon as a baseline, which beats RALPS on most inputs, and P14 replaces the union grid by a parallel samplesort: P14.1 added it, P14.2 checked it on the correctness matrix, and P14.3 measured it: it ties with Rayon on spread keys at 10,000,000 keys and loses on repeated keys. P15 adds equality buckets and a threshold measured for the samplesort, then measures it again: P15.1 added the equality buckets. The earlier [planning estimate](DEV_PLAN.md#remaining-work-estimate---2026-12-24) of 2026-12-24 is kept for the record. All measurements come from one laptop (Intel Core i7-10850H, 6 cores) with an integrated Intel UHD Graphics. CUDA, a discrete or NVIDIA GPU, other machines and the baselines of the benchmark protocol other than the Rust standard sort and the parallel sort of Rayon were not measured; see the [negative results](docs/research/30-negative-results.md), the [claim review](docs/research/31-claim-review.md) and the [raw manifest](docs/research/32-reproduction.md).

**[Roadmap of the 15 phases](DEV_PLAN.md#roadmap)**

Unchecked means not verified. Do not mark a parent complete until every applicable child has evidence.

## P01 - Formalization

Dependencies: none; target METHOD.md.

- [x] P01.1 Define total order and bit preservation
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for define total order and bit preservation.
  - [x] Implement or document the contract in METHOD.md.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `aa60d03` plus the P01.1 changes:
  R01 and R02 reference cases in `tests/numeric_order_contract.rs` passed (3 tests).
  `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test --all` (4 tests total), and `python3 -m unittest discover -s experiments`
  (5 tests) each exited 0 with Rust and Cargo 1.98.0 and Python 3.7.3.
  Applied architecture review, numeric correctness, security hardening, CI quality gates,
  and definition-of-done procedures.
  [PR #5](https://github.com/guillaumeboileaupro/RALPS/pull/5) is merged. The source-layout check passed and
  the Codex review had no findings. CI does not run the Rust or Python tests. CUDA was not run.

- [x] P01.2 Prove exact union membership
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for prove exact union membership.
  - [x] Implement or document the contract in METHOD.md.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `4699475` plus the P01.2 changes: R04 and R05 cases in
  `tests/union_membership_contract.rs` passed (6 tests), including all 16,384 pairs of candidate
  subsets on a seven-key domain. The proof corrects an earlier claim: exact marginals do determine
  the union counts (METHOD.md, Lemma 2c). Applied numeric correctness and definition-of-done.
  `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all`
  (10 tests total), and `python3 -m unittest discover -s experiments` (5 tests) each exited 0.
  [PR #6](https://github.com/guillaumeboileaupro/RALPS/pull/6) is merged. The source-layout check passed and
  the Codex review had no findings. CI does not run the Rust or Python tests. CUDA was not run.

- [x] P01.3 Prove scatter disjointness
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for prove scatter disjointness.
  - [x] Implement or document the contract in METHOD.md.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `a7bcc55` plus the P01.3 changes: R06 cases in
  `tests/scatter_disjointness_contract.rs` passed (6 tests), including all 19,683 count matrices
  for three workers, three bins and counts from 0 to 2. `cargo fmt --all -- --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --all` (16 tests total), and
  `python3 -m unittest discover -s experiments` (5 tests) each exited 0.
  Applied parallel scatter, numeric correctness and definition-of-done procedures.
  [PR #7](https://github.com/guillaumeboileaupro/RALPS/pull/7) is merged. The source-layout check passed and
  the Codex review had no findings. CI does not run the Rust or Python tests. CUDA was not run.

- [x] P01.4 Prove recursive termination
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for prove recursive termination.
  - [x] Implement or document the contract in METHOD.md.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `0edf936` plus the P01.4 changes: R08 cases in
  `tests/recursion_termination_contract.rs` passed (6 tests), including all 5,461 inputs of up to
  six keys over four values, with five grids and three depth limits. `cargo fmt --all -- --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --all` (22 tests total), and
  `python3 -m unittest discover -s experiments` (5 tests) each exited 0.
  Applied numeric correctness and definition-of-done procedures.
  [PR #8](https://github.com/guillaumeboileaupro/RALPS/pull/8) is merged. The source-layout check passed and
  the Codex review had no findings. CI does not run the Rust or Python tests. CUDA was not run.

- [x] P01.5 Derive work/span and traffic bounds
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for derive work/span and traffic bounds.
  - [x] Implement or document the contract in METHOD.md.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `cebc268` plus the P01.5 changes: `tests/cost_bounds_contract.rs`
  passed (4 tests). It counts key accesses for 800 combinations of input and configuration and
  reaches the traffic bound of Lemma 8. `cargo fmt --all -- --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --all` (26 tests total), and
  `python3 -m unittest discover -s experiments` (5 tests) each exited 0.
  The span and time bounds are derived but not tested. No performance was measured.
  Applied numeric correctness, benchmark integrity and definition-of-done procedures.
  [PR #9](https://github.com/guillaumeboileaupro/RALPS/pull/9) is merged. The source-layout check passed. The
  Codex review had one finding on the rejected-root span. Commit `59e73fb` fixed it, and Codex did not
  review that commit. CI does not run the Rust or Python tests. CUDA was not run.

- [x] P01.6 Review radix/sample sort prior art
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for review radix/sample sort prior art.
  - [x] Implement or document the contract in METHOD.md.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `0c91d8c` plus the P01.6 changes: `docs/research/13-prior-art.md`
  reviews 16 sources and records how each one was accessed. `tests/float_prefix_grid_contract.rs`
  passed (3 tests) for Lemma 11. `cargo fmt --all -- --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --all` (29 tests total), and
  `python3 -m unittest discover -s experiments` (5 tests) each exited 0.
  The search was targeted, not systematic. Repeat it before any novelty claim.
  Applied numeric correctness, benchmark integrity and definition-of-done procedures.
  [PR #10](https://github.com/guillaumeboileaupro/RALPS/pull/10) is merged. The source-layout check passed and
  the Codex review had no findings. CI did not run the Rust or Python tests. CUDA was not run.

## P02 - Workspace

Dependencies: P01; target Cargo.toml.

- [x] P02.1 Create core CPU GPU bench crates
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for create core cpu gpu bench crates.
  - [x] Implement or document the contract in Cargo.toml.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `62349d9` plus the P02.1 changes: `tests/workspace_boundaries.rs`
  passed (5 tests) for the dependency rules of ARCHITECTURE.md. `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` with and without `--all-features`,
  `cargo test --workspace` (34 tests total), and `python3 -m unittest discover -s experiments` (5 tests)
  each exited 0 with Rust and Cargo 1.98.0. `Cargo.lock` contains only workspace crates.
  The new crates have no implementation. `.github/workflows/tests.yml` adds these checks to CI.
  Applied architecture review, CI quality gates, package verification and definition-of-done.
  [PR #11](https://github.com/guillaumeboileaupro/RALPS/pull/11) is merged. The source-layout and tests checks
  passed. The Codex review had one finding on default workspace members. Commit `48a244b` fixed it, and a
  second review had no findings. CUDA was not run.

- [x] P02.2 Define typed config and errors
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for define typed config and errors.
  - [x] Implement or document the contract in Cargo.toml.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  The contract is in `crates/ralps-core` and ARCHITECTURE.md, because Cargo.toml cannot express it.
  Local evidence on baseline `da35481` plus the P02.2 changes:
  `crates/ralps-core/tests/config_and_errors.rs` passed (8 tests). `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` with and without `--all-features`,
  `cargo test --workspace` (42 tests total), and `python3 -m unittest discover -s experiments`
  (5 tests) each exited 0 with Rust and Cargo 1.98.0. The default values are not calibrated.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #12](https://github.com/guillaumeboileaupro/RALPS/pull/12) is merged. The source-layout and tests checks
  passed, and the Codex review had no findings. CUDA was not run.

- [x] P02.3 Implement six-type oracle
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement six-type oracle.
  - [x] Implement or document the contract in Cargo.toml.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  The contract is in `crates/ralps-core` and ARCHITECTURE.md, because Cargo.toml cannot express it.
  Local evidence on baseline `2bbeb35` plus the P02.3 changes:
  `crates/ralps-core/tests/key_order_and_oracle.rs` passed (6 tests) for the six key types, and a
  documentation test confirms that `u8` is rejected. `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` with and without `--all-features`,
  `cargo test --workspace` (49 tests total), and `python3 -m unittest discover -s experiments`
  (5 tests) each exited 0 with Rust and Cargo 1.98.0.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #13](https://github.com/guillaumeboileaupro/RALPS/pull/13) is merged. The source-layout and tests checks
  passed, and the Codex review had no findings. CUDA was not run.

- [x] P02.4 Test empty singleton and extrema
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for test empty singleton and extrema.
  - [x] Implement or document the contract in Cargo.toml.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  The contract is R01 and R02 in METHOD.md, Section 2. This task adds tests only. Earlier tests covered
  the empty input for `i32` and extrema for a few arrangements, but not singletons of every type.
  Local evidence on baseline `cf79a70` plus the P02.4 changes: `crates/ralps-core/tests/edge_inputs.rs`
  passed (3 tests). `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` with and without `--all-features`,
  `cargo test --workspace` (52 tests total), and `python3 -m unittest discover -s experiments`
  (5 tests) each exited 0 with Rust and Cargo 1.98.0.
  Applied numeric correctness and definition-of-done procedures.
  [PR #14](https://github.com/guillaumeboileaupro/RALPS/pull/14) is merged. The source-layout and tests checks
  passed, and the Codex review had no findings. CUDA was not run.

- [x] P02.5 Test NaN payloads and signed zero
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for test nan payloads and signed zero.
  - [x] Implement or document the contract in Cargo.toml.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  The contract is R01 and R02 in METHOD.md, Section 2. This task adds tests only.
  Local evidence on baseline `3776700` plus the P02.5 changes: `crates/ralps-core/tests/nan_and_zero.rs`
  passed (4 tests). `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` with and without `--all-features`,
  `cargo test --workspace` (56 tests total), and `python3 -m unittest discover -s experiments`
  (5 tests) each exited 0 with Rust and Cargo 1.98.0 on x86-64. Other targets were not tested.
  Applied numeric correctness and definition-of-done procedures.
  [PR #15](https://github.com/guillaumeboileaupro/RALPS/pull/15) is merged. The source-layout and tests checks
  passed, and the Codex review had no findings. CUDA was not run.

## P03 - Generators

Dependencies: P02; target crates/ralps-bench.

- [x] P03.1 Implement seeded uniform and log-uniform
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement seeded uniform and log-uniform.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `eb47542` plus the P03.1 changes: R13 cases in
  `crates/ralps-bench/tests/uniform_generators.rs` passed (7 tests) for the six key types. The expected
  sequences come from an independent Python calculation with exact integers and fractions.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (88 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Keys were generated only on x86-64 Linux.
  Applied architecture review, numeric correctness, benchmark integrity and definition-of-done procedures.
  [PR #22](https://github.com/guillaumeboileaupro/RALPS/pull/22) is merged. The source-layout, tests and
  phase-order checks passed. The Codex review found a rounding bias in narrow float ranges, which was fixed
  with a new test. CUDA was not run.

- [x] P03.2 Implement normal and lognormal
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement normal and lognormal.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `400ee19` plus the P03.2 changes: R13 cases in
  `crates/ralps-bench/tests/normal_generators.rs` (9 tests) and `crates/ralps-bench/src/math.rs` (2 tests)
  passed. The expected sequences come from an independent Python calculation with 50 decimal digits.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (99 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Keys were generated only on x86-64 Linux.
  Applied architecture review, numeric correctness, benchmark integrity and definition-of-done procedures.
  [PR #23](https://github.com/guillaumeboileaupro/RALPS/pull/23) is merged. The source-layout, tests and
  phase-order checks passed. The Codex review found an intermediate overflow and a rounding error at the
  largest key, which were fixed with new tests. CUDA was not run.

- [x] P03.3 Implement exponential Pareto Zipf
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement exponential pareto zipf.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `84e9945` plus the P03.3 changes: R13 cases in
  `crates/ralps-bench/tests/skewed_generators.rs` (11 tests) and `crates/ralps-bench/src/math.rs` (4 tests)
  passed. The expected sequences come from an independent Python calculation with 50 decimal digits.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (112 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Keys were generated only on x86-64 Linux.
  Applied architecture review, numeric correctness, benchmark integrity and definition-of-done procedures.
  [PR #24](https://github.com/guillaumeboileaupro/RALPS/pull/24) is merged. The source-layout, tests and
  phase-order checks passed. The Codex review found two errors in the Pareto shape check next to the largest
  key, which were fixed with new tests. CUDA was not run.

- [x] P03.4 Implement multimodal duplicates constant
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement multimodal duplicates constant.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `40935c8` plus the P03.4 changes: R13 cases in
  `crates/ralps-bench/tests/mixture_generators.rs` passed (7 tests) for the six key types. The expected
  sequences come from an independent Python calculation with 50 decimal digits.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (119 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Keys were generated only on x86-64 Linux.
  Applied architecture review, numeric correctness, benchmark integrity and definition-of-done procedures.
  [PR #25](https://github.com/guillaumeboileaupro/RALPS/pull/25) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P03.5 Implement sorted reverse narrow clusters
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement sorted reverse narrow clusters.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `de79db6` plus the P03.5 changes: R13 cases in
  `crates/ralps-bench/tests/ordered_generators.rs` passed (6 tests) for the six key types. The expected
  cluster sequences come from an independent Python calculation.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (125 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Keys were generated only on x86-64 Linux.
  Applied architecture review, numeric correctness, benchmark integrity and definition-of-done procedures.
  [PR #26](https://github.com/guillaumeboileaupro/RALPS/pull/26) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P03.6 Hash inputs and record manifest
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for hash inputs and record manifest.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `8e099a5` plus the P03.6 changes: R13 cases in
  `crates/ralps-bench/tests/input_manifest.rs` (5 tests) and `crates/ralps-bench/src/sha256.rs` (3 tests)
  passed. SHA-256 matches the FIPS 180-4 examples. An independent Python program generated the 78 inputs of
  `crates/ralps-bench/tests/data/reference_inputs.jsonl` again from their manifest lines. 73 hashes were
  identical. The other 5 are `f64` inputs that use `ln` or `exp`, which Python calculated with 50 digits, so
  their last bits were expected to differ. `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` with and without `--all-features`,
  `cargo test --workspace` (133 tests total), `python3 -m unittest discover -s experiments` (5 tests) and
  `python3 scripts/phase_guard.py` each exited 0 with Rust and Cargo 1.98.0 on x86-64 Linux.
  Applied architecture review, numeric correctness, benchmark integrity and definition-of-done procedures.
  [PR #27](https://github.com/guillaumeboileaupro/RALPS/pull/27) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CI generated the 78 reference inputs with
  the same hashes, also on Linux. CUDA was not run.

## P04 - Profiling

Dependencies: P03; target crates/ralps-core.

P04.1 to P04.4 were done before the P03 prerequisite was added. Their evidence stays valid. P04.5 to
P04.7 were done after P03 was complete.

- [x] P04.1 Reduce bounds
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for reduce bounds.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `c3ae7b9` plus the P04.1 changes: R03 cases in
  `crates/ralps-core/tests/region_bounds.rs` passed (4 tests) for the six key types.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (60 tests total), and
  `python3 -m unittest discover -s experiments` (5 tests) each exited 0 with Rust and Cargo 1.98.0.
  The reduction is sequential. Its speed was not measured. P03 is still open, and P04 does not
  depend on it. Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #16](https://github.com/guillaumeboileaupro/RALPS/pull/16) is merged. The source-layout and tests checks
  passed, and the Codex review had no findings. CUDA was not run.

- [x] P04.2 Construct widened linear grid
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for construct widened linear grid.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `29dc4d0` plus the P04.2 changes: linear cases of R04 in
  `crates/ralps-core/tests/linear_grid.rs` passed (8 tests) for the six key types.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (68 tests total), and
  `python3 -m unittest discover -s experiments` (5 tests) each exited 0 with Rust and Cargo 1.98.0.
  Candidates can be repeated or equal to a bound until P04.4 clips and deduplicates them.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #17](https://github.com/guillaumeboileaupro/RALPS/pull/17) is merged. The source-layout and tests checks
  passed, and the Codex review had no findings. CUDA was not run.

- [x] P04.3 Construct geometric grid and signed regions
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for construct geometric grid and signed regions.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `db12a2a` plus the P04.3 changes: geometric cases of R04 in
  `crates/ralps-core/tests/geometric_grid.rs` passed (7 tests) for the six key types.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (75 tests total), and
  `python3 -m unittest discover -s experiments` (5 tests) each exited 0 with Rust and Cargo 1.98.0.
  Candidates are approximate by contract. They can be repeated or equal to a bound until P04.4.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #18](https://github.com/guillaumeboileaupro/RALPS/pull/18) is merged. The source-layout and tests checks
  passed, and the Codex review had no findings. CUDA was not run.

- [x] P04.4 Deduplicate rounded boundaries
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for deduplicate rounded boundaries.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `3277c9a` plus the P04.4 changes: R05 cases in
  `crates/ralps-core/tests/union_grid.rs` passed (6 tests). `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` with and without `--all-features`,
  `cargo test --workspace` (81 tests total), and `python3 -m unittest discover -s experiments`
  (5 tests) each exited 0 with Rust and Cargo 1.98.0.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #20](https://github.com/guillaumeboileaupro/RALPS/pull/20) is merged. The source-layout and tests checks
  passed, and the Codex review had no findings. CUDA was not run.

- [x] P04.5 Implement exact union counts
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement exact union counts.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `eed0226` plus the P04.5 changes: R04 cases passed in
  `crates/ralps-core/tests/union_counts.rs` (6 tests), `crates/ralps-core/src/histogram.rs` (1 test) and
  `crates/ralps-bench/tests/profile_distributions.rs` (2 tests). The last file compares the counts of the 13
  protocol distributions for the six key types with positions in the sorted keys.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (142 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Counting is sequential. Its speed was not measured.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #29](https://github.com/guillaumeboileaupro/RALPS/pull/29) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P04.6 Derive both marginals
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for derive both marginals.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `81ae02c` plus the P04.6 changes: Lemma 2 cases passed in
  `crates/ralps-core/tests/marginals.rs` (4 tests) and `crates/ralps-core/src/histogram.rs` (1 new test).
  They include Example A of `docs/research/11-worked-examples.md`.
  `crates/ralps-bench/tests/profile_distributions.rs` also checks both marginals of the 13 protocol
  distributions for the six key types.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (147 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #30](https://github.com/guillaumeboileaupro/RALPS/pull/30) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P04.7 Test against independent membership oracle
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for test against independent membership oracle.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `fb5afe1` plus the P04.7 changes: R04, R05 and Lemma 1 and 2 cases passed in
  `crates/ralps-bench/tests/membership_oracle.rs` (3 tests) for the six key types. The oracle tests every
  cell for each key and has its own key order, regions and bounds. It covers the protocol distributions,
  random encodings, and the keys next to every boundary. The oracle test alone detected nine deliberate
  errors in a copy of `ralps-core`. The grids and histograms needed no correction.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (150 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #31](https://github.com/guillaumeboileaupro/RALPS/pull/31) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

## P05 - Scatter

Dependencies: P04; target crates/ralps-core.

- [x] P05.1 Implement checked prefix sums
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement checked prefix sums.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `91e14d6` plus the P05.1 changes: the R06 offset cases passed in
  `crates/ralps-core/tests/bin_offsets.rs` (6 tests). They include Example D of
  `docs/research/11-worked-examples.md`, empty bins, inconsistent totals and overflow. They also check that
  each range of the sorted block holds only the keys of its cell. The tests detected ten deliberate errors
  in a copy of the crate. Counts that do not fit a 32-bit `usize` were not tested, because the tests ran only
  on a 64-bit platform.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (156 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured.
  Applied architecture review, parallel scatter, numeric correctness and definition-of-done procedures.
  [PR #33](https://github.com/guillaumeboileaupro/RALPS/pull/33) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P05.2 Reserve per-worker offsets
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for reserve per-worker offsets.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `2f68f8e` plus the P05.2 changes: the R06 and Lemma 3 cases passed in
  `crates/ralps-core/tests/worker_offsets.rs` (7 tests). They include Example D of
  `docs/research/11-worked-examples.md`, every 3 x 3 count matrix with counts up to 2, uneven chunks, empty
  and hot bins, counts that do not match the chunks, and overflow. They also check that the ranges of each
  chunk hold its keys after a stable sort by cell. The tests detected 12 deliberate errors in a copy of
  the crate. Two other errors removed one of the two overflow checks of the totals. Each check covers
  the other, and removing both was detected. One more change was equivalent to the original code.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (163 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured.
  Applied architecture review, parallel scatter, numeric correctness and definition-of-done procedures.
  [PR #34](https://github.com/guillaumeboileaupro/RALPS/pull/34) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P05.3 Implement scalar scatter
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement scalar scatter.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `244ac5d` plus the P05.3 changes: the R06 and Lemma 3 and 4 cases passed in
  `crates/ralps-core/tests/scalar_scatter.rs` (6 tests). The output is compared bit for bit with a stable
  sort of the keys by bin, for integers, both float types, NaN payloads and signed zeros, chunks of 1 to all
  keys, empty and hot bins. Sorting each cell of the output then sorts the block. Invalid chunks and short
  outputs are rejected before any write, and a key moved to another bin after counting is caught by the
  cursor. The tests detected 14 deliberate errors in a copy of the crate, after one test was added for a
  chunk longer than its ranges.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (169 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured.
  Applied architecture review, parallel scatter, numeric correctness and definition-of-done procedures.
  [PR #35](https://github.com/guillaumeboileaupro/RALPS/pull/35) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P05.4 Test empty and hot bins
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for test empty and hot bins.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `6522c7f` plus the P05.4 changes: the R06 and Lemma 3 and 4 cases passed in
  `crates/ralps-bench/tests/scatter_distributions.rs` (8 tests). They count, reserve and scatter the 13 protocol
  distributions for the six key types with B = 2, 16 and 256, and with equal, single, uneven and empty chunks.
  Each key type must produce empty bins, a bin with at least 90% of the keys, and such a bin whose keys all come
  from one chunk. A dedicated input per key type has 1,000 copies of the largest key, then 19,000 copies of a
  middle key, with a chunk boundary between them. Without it, the last check fails. Blocks of 0 to 9 keys have more chunks than keys. The output matches a stable sort by cell bit
  for bit, and sorting each cell gives the reference sort. A bin cannot hold every key of a block with several
  bins, because the smallest and largest keys are in the first and last bins. This test alone detected 11
  deliberate errors in a copy of `ralps-core`. The production code needed no correction.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (177 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured.
  Applied parallel scatter, numeric correctness and definition-of-done procedures.
  [PR #36](https://github.com/guillaumeboileaupro/RALPS/pull/36) is merged. The source-layout, tests and
  phase-order checks passed. The Codex review found that the single-chunk check could pass without a hot
  bin; the dedicated input fixed it, and the second review had no findings. CUDA was not run.

- [x] P05.5 Prove bitwise permutation
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for prove bitwise permutation.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `477dc91` plus the P05.5 changes: the R06 and Lemma 3 (b) and (c) cases passed
  in `crates/ralps-core/tests/scatter_permutation.rs` (3 tests). The production scatter moves the index of each
  key with the same offsets. Each index must appear once in the block and positions after it must stay
  unwritten, so each position is written exactly once. Each range of a worker and a cell must hold the
  indices of that chunk and cell in chunk order. The moved keys must equal the input keys at those indices
  bit for bit, and sorting each cell must give the reference sort. The cases are 1,800 random blocks of up
  to 399 keys for the six key types, from random bit patterns, NaN payloads, signaling NaNs, signed zeros,
  subnormals and extrema, with 1 to 9 random chunks, empty ones included, and B from 2 to 1,000, plus
  empty and constant blocks. The tests detected 10 deliberate errors in a copy of the crate: lost,
  duplicated, swapped and out-of-range writes. The production code needed no correction.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (180 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured.
  Applied parallel scatter, numeric correctness and definition-of-done procedures.
  [PR #37](https://github.com/guillaumeboileaupro/RALPS/pull/37) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P05.6 Reconcile scratch ownership
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for reconcile scratch ownership.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `308c363` plus the P05.6 changes: the R14 and METHOD.md Section 8 cases passed in
  `crates/ralps-core/tests/buffer_ownership.rs` (8 tests). A test recursion splits blocks with the production
  grids, offsets and scatter, sorts its leaves in either array and reconciles them. The result must pass the
  oracle and the copied count must equal the keys of the scratch leaves, for five key types, depth limits 0
  to 8 and B = 2, 3 and 8. Leaves must occur in both arrays. Gaps, overlaps, unordered, reversed, short and
  long leaf lists are rejected without a copy. Allocations that cannot fit return `None`. The tests detected
  13 of 14 deliberate errors in a copy of the crate. The survivor refused only sizes above 2^40 instead of
  asking the allocator. A real allocation failure was not tested, because it needs a very large allocation
  that Linux can overcommit. The test recursion is not the recursion of P06.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (188 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured.
  Applied architecture review, parallel scatter, security, numeric correctness and definition-of-done
  procedures.
  [PR #38](https://github.com/guillaumeboileaupro/RALPS/pull/38) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

## P06 - Recursion

Dependencies: P05; target crates/ralps-core.

- [x] P06.1 Define cost score and target load
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for define cost score and target load.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `3b6f13b` plus the P06.1 changes: the R07 and R08 cases passed in
  `crates/ralps-core/tests/cost_score.rs` (9 tests). They include Example B of
  `docs/research/11-worked-examples.md`, rounding of the target and the limit, extreme values, the leaf and
  split formulas, rejection without progress or savings, negative, NaN and infinite coefficients,
  estimates that overflow, and the ranking of candidates. The tests detected 18 of 20 deliberate errors in a copy of the crate. The two others were
  equivalent to the original code. The coefficients are not calibrated and no time was measured.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (197 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured.
  Applied architecture review, benchmark integrity, numeric correctness and definition-of-done procedures.
  [PR #40](https://github.com/guillaumeboileaupro/RALPS/pull/40) is merged. The source-layout, tests and
  phase-order checks passed. The Codex review found that an infinite coefficient could accept a split; the
  fix rejects invalid coefficients and nonfinite estimates, and the second review had no findings. CUDA was
  not run.

- [x] P06.2 Coalesce contiguous cells
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for coalesce contiguous cells.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `f62580b` plus the P06.2 changes: the R07 cases passed in
  `crates/ralps-core/tests/partitions.rs` (7 tests). Coalescing is compared with every grouping of every
  array of up to 6 cells with counts 0 to 3 and limits 0 to 7, and gives the fewest valid bins. The linear
  and geometric candidates give the marginals, including Example A. Example B gives bins of 130k, 70k,
  480k, 170k, 110k and 40k keys. Coalesced bins of real keys scatter into blocks that sort to the reference
  order. The tests found that grouping chunk counts compared the wrong length, which is fixed. They
  detected 17 deliberate errors in a copy of the crate.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (204 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured.
  Applied architecture review, parallel scatter, numeric correctness and definition-of-done procedures.
  [PR #41](https://github.com/guillaumeboileaupro/RALPS/pull/41) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P06.3 Add quantile and radix fallback
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for add quantile and radix fallback.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `7f52cb4` plus the P06.3 changes: the R07 cases passed in
  `crates/ralps-core/tests/fallback_grids.rs` (5 tests) and in a new unit test of `crates/ralps-core/src/key.rs`.
  The order-preserving encoding follows the total order and gives back the original bits for 4,000 random
  and special keys of each type. Quantile and radix values were computed by hand, including the cells of
  Lemma 11 in [1, 2). The counts of the fallback grids of six key types match the sorted keys. A cluster of
  9,900 keys that the union and radix grids leave in one cell is split by the quantile grid, which the
  score then chooses, and the scatter with that grid sorts the block. The tests detected 14 of 16
  deliberate errors in a copy of the crate. The two others were equivalent to the original code.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (210 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #42](https://github.com/guillaumeboileaupro/RALPS/pull/42) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P06.4 Guard no progress and constant keys
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for guard no progress and constant keys.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `aea8062` plus the P06.4 changes: the R08 and Lemma 5 and 6 cases passed in
  `crates/ralps-core/tests/progress_guards.rs` (6 tests). They check the order of the leaf reasons, that
  constant means equal bits, and that adjacent integers, the two zeros and adjacent NaN payloads make no
  progress with the union, coalesced, quantile and radix candidates. A test recursion with these guards
  sorts Example C, identical keys with a separate constant child, two values, zeros, NaN payloads, a
  geometric sequence, distinct keys, one outlier and tiny inputs, within the node and depth bounds of
  Lemma 5. Constant leaves are never sorted. The tests detected 10 deliberate errors in a copy of the
  crate, after one test was added. The score does not know that a constant child is free to sort, so
  copies mixed with a few other keys can stay in one sorted leaf.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (216 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #43](https://github.com/guillaumeboileaupro/RALPS/pull/43) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P06.5 Bound depth and scratch
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for bound depth and scratch.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `768be82` plus the P06.5 changes: the R08, R14 and Lemma 5 cases passed in
  `crates/ralps-core/tests/memory_bounds.rs` (4 tests). The metadata and plan sizes were computed by
  hand, and sizes that overflow return no plan. The plan has the key type of its scratch, which two
  documentation tests check. A budget admits the plan up to its exact total and refuses one byte less,
  which makes the block one `MemoryBudget` leaf sorted without scratch. Constant, empty and small blocks
  need no scratch under a zero budget. A test recursion with the guards, one scratch array and the P05
  buffers sorts random keys, a geometric sequence, distinct keys, floats in all seven regions and two
  adjacent values, within the depth bound and the metadata of one depth-first path. The metadata of each
  split node is measured on its structures and compared with the model. The tests detected 25 of 27
  deliberate errors in a copy of the crate, after missing overflow cases were added. The two others were
  equivalent to the original code. The bounds hold for one path; parallel children and parallel scatter
  cursors are left to P07.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (223 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed and memory use were not measured.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #44](https://github.com/guillaumeboileaupro/RALPS/pull/44) is merged. The source-layout, tests and
  phase-order checks passed. The Codex review found that the plan was not tied to its key type and that
  the metadata was undercounted. Both were fixed, and the next review had no findings. CUDA was not run.

- [x] P06.6 Test adversarial skew
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for test adversarial skew.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `8e4a5d0` plus the P06.6 changes: the R07, R08 and R14 cases passed in
  `crates/ralps-bench/tests/recursion_skew.rs` (7 tests). This file is in `ralps-bench` because the core
  must not depend on the generators. The contract is in METHOD.md Section 7, and the core code did not
  change. A complete test recursion sorts every input of 40,000 keys with and without the quantile and
  radix grids, and its output has the bits of the reference sort. Smooth distributions leave no
  overloaded leaf to sort. With hot keys, every such leaf holds two adjacent keys or mostly copies of
  one key. One outlier among identical keys, a cluster hidden from the sample and nested clusters at the
  depth limit also leave an overloaded leaf. These are limits of balance, not of correctness. The tests
  detected 13 of 13 deliberate errors in a copy of the core.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (230 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured. The recursion is a sequential test driver. No crate
  has a production recursion yet.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #45](https://github.com/guillaumeboileaupro/RALPS/pull/45) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P06.7 Assemble the sequential recursion
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for assemble the sequential recursion.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  This task was added after P06.6, because the recursion existed only in tests and no P07 task covers it.
  Local evidence on baseline `d76be18` plus the P06.7 changes: the R07, R08 and R14 cases passed in
  `crates/ralps-core/tests/block_recursion.rs` (8 tests), in two unit tests of `recursion.rs` and in
  `crates/ralps-bench/tests/recursion_skew.rs` (7 tests), which now runs `sort_block` instead of a test
  recursion. Every sequence of up to 6 keys over 5 values is sorted for i32 and f32, and 20,000 random
  bit patterns for each of the six key types. The leaves cover the block once in position order, the
  chunk size does not change the recursion, and the budget decides at its exact limit between the
  recursion and one leaf. The fallback grids are counted only when a child stays overloaded. The tests
  detected 22 of 23 deliberate errors in a copy of the crates, after four missing cases were added. The
  other one removes a final check that cannot fail while the offsets cover the block.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (240 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed and memory use were not measured, and the score is not calibrated.
  Applied architecture review, numeric correctness and definition-of-done procedures.
  [PR #46](https://github.com/guillaumeboileaupro/RALPS/pull/46) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

## P07 - CPU

Dependencies: P06; target crates/ralps-cpu.

- [x] P07.1 Create shared Rayon pool
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for create shared rayon pool.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `ec1e7fc` plus the P07.1 changes: the R10 cases of the pool passed in
  `crates/ralps-cpu/tests/cpu_pool.rs` (7 tests) and in one unit test of `pool.rs`. A pool has exactly
  the requested workers, also when `RAYON_NUM_THREADS` is set. Nested and concurrent calls stay on the
  same workers, a panic reaches the caller without breaking the pool, and concurrent first calls start
  the shared pool once. Too many workers and threads that cannot start return a typed error.
  Rayon 1.12.0 is the first external dependency. It brings rayon-core 1.13.0, crossbeam-deque 0.8.8,
  crossbeam-epoch 0.9.21, crossbeam-utils 0.8.23 and either 1.19.0. All come from crates.io with
  checksums and are MIT or Apache-2.0. They contain unsafe code, which was counted but not audited.
  `cargo audit` reported no advisory. A test rejects any external package that is not in this list.
  In a copy of the crate, 10 of 11 deliberate errors failed the tests. The other one adds the calling
  thread to the pool, and it blocks them until a timeout. Removing the limit of workers was not tried,
  because it would start about 65,000 threads.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (249 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured. No step of the sort uses the pool yet.
  Applied architecture review, package verification, security and definition-of-done procedures.
  [PR #48](https://github.com/guillaumeboileaupro/RALPS/pull/48) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P07.2 Implement private histograms
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement private histograms.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `498b18c` plus the P07.2 changes: the R05 and R10 cases passed in
  `crates/ralps-cpu/tests/private_histograms.rs` (4 tests) and in one unit test of `count.rs`. The
  histogram of each chunk is compared with a scan of the stored boundaries, for the six key types, 1, 2,
  3 and 8 workers and chunks of 64 keys up to the whole node. The histograms then reserve a scatter that
  sorts the node. Sorted, hot, constant, tiny and empty inputs are covered. A key outside the bounds is
  an error in the first, middle and last chunks. The unit test shows that four chunks run at the same
  time on the four workers of the given pool.
  The tests detected 9 of 10 deliberate errors in a copy of the crate, after a check of the pool in use
  was added. The other one lets Rayon group the chunks in fewer tasks, which does not change the counts.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (254 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured. The counts are not added in parallel yet (P07.3).
  Applied architecture review, parallel scatter, numeric correctness and definition-of-done procedures.
  [PR #49](https://github.com/guillaumeboileaupro/RALPS/pull/49) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P07.3 Reduce counts deterministically
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for reduce counts deterministically.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `012a203` plus the P07.3 changes: the R05 and R10 cases passed in
  `crates/ralps-cpu/tests/reduced_counts.rs` (3 tests) and in one unit test of `reduce.rs`. The sums are
  compared with sums in 128 bits for 0 to 17 chunks, 0 to 5,000 cells and 1, 2, 3 and 8 workers. The sum
  of the private histograms is the histogram of the whole node, in any order of the chunks. The largest
  64-bit sum is accepted and one more key is an error. A row of another length is the same error wherever
  it is, also with an overflow. The unit test shows that four ranges of cells are added at the same time
  by the four workers of the given pool.
  The tests detected 11 of 11 deliberate errors in a copy of the crate.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (258 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed was not measured. Each task adds the chunks one after the other, so
  the span is linear in their number, unlike the reduction that Lemma 10 assumes.
  Applied architecture review, parallel scatter, numeric correctness and definition-of-done procedures.
  [PR #50](https://github.com/guillaumeboileaupro/RALPS/pull/50) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P07.4 Schedule independent leaves
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for schedule independent leaves.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `a897e83` plus the P07.4 changes: the R07, R10 and R14 cases passed in
  `crates/ralps-cpu/tests/parallel_recursion.rs` (7 tests), in four unit tests of `schedule.rs` and in two
  new tests of `ralps-core`. The sorted keys are checked by the oracle, and the leaves and totals are those
  of the sequential recursion, for 1, 2, 3 and 8 workers, the six key types, and clustered, hot, sorted and
  reversed inputs, with and without the fallback grids. Large leaves finish in both arrays. The budget decides
  at the exact limit of `block_plan`. Leaves run at the same time on the four workers of the given pool, a
  panic of the callback reaches the caller, and concurrent blocks share one pool.
  The core recursion was divided into reusable nodes and steps, and its earlier tests still pass.
  The tests detected 29 of 30 deliberate errors in a copy of the crates, after four missing cases were
  added. The other one starts a block of exactly the limit as one task by another path, with the same result.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (271 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed and real memory were not measured. Large nodes are split one after the
  other and their scatter is sequential, so Lemma 10 does not describe this recursion yet.
  Applied architecture review, parallel scatter, numeric correctness and definition-of-done procedures.
  [PR #51](https://github.com/guillaumeboileaupro/RALPS/pull/51) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P07.5 Audit disjoint writes
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for audit disjoint writes.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  This task also adds the parallel scatter, because the scatter was sequential and no P07 task covers it.
  Local evidence on baseline `68647bd` plus the P07.5 changes: the R06 and R10 cases passed in
  `crates/ralps-cpu/tests/disjoint_scatter.rs` (5 tests), in the extended unit test of the steps in
  `schedule.rs`, and in a new test of `tests/workspace_boundaries.rs`. METHOD.md Section 12 lists the memory
  that each parallel step writes and why no other task can write it. The writes are exclusive borrows and
  every crate forbids unsafe code, so the compiler proves that they are disjoint. The unsafe code of Rayon
  and of the standard library was not audited, and no race detector was run.
  Each key carries its input position, and every output position is written once in stable order for 60
  random shapes and 1, 2, 3 and 8 workers. An error never writes in the range of another chunk, and the
  error of the first chunk is returned. Four chunks run at the same time on the given pool. The memory plan
  counts the output slices, and the parallel recursion still equals the sequential one.
  The tests detected 17 of 17 deliberate errors in a copy of the crates.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (277 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Speed and real memory were not measured. The offsets and the cuts of the output
  are sequential, and large nodes are split one after the other.
  Applied architecture review, parallel scatter, numeric correctness and definition-of-done procedures.
  [PR #52](https://github.com/guillaumeboileaupro/RALPS/pull/52) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P07.6 Measure worker scaling
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for measure worker scaling.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `16207e3` plus the P07.6 changes: the program `worker_scaling` and the module
  `scaling.rs` are in `crates/ralps-bench`, because no production crate may depend on the generators. The code
  of the sort did not change. `crates/ralps-bench/tests/scaling_measurements.rs` (4 tests) and one unit test check the sorters,
  the input, the repetitions, the recursion, the passes and the quartiles, but no time.
  The raw times are in `docs/validation/p07-6-scaling-1m.jsonl` and `p07-6-scaling-10m.jsonl`, and the
  report is `docs/research/14-worker-scaling.md`. Six inputs of u64 keys were measured 10 times on a
  6-core laptop in use. The result is unfavorable: 12 workers are 4.9 to 5.9 times faster than one, except on
  constant keys, but one thread is 4 to 7 times slower than the standard sort on random inputs. 12 workers
  only reach about the time of the standard sort on one thread. The first split alone costs more than this
  sort, mostly in the count and the scatter. One earlier run was rejected, because another project used
  the machine.
  The tests detected 12 of 12 deliberate errors in a copy of the crates, after a test of the input that each
  sort receives was added. This test needed a function of its own, which was extracted after the kept runs
  without a change of the timed code.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (282 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Parallel baselines, cache misses, bandwidth and peak memory were not measured.
  Applied benchmark protocol, architecture review, numeric correctness and definition-of-done procedures.
  [PR #53](https://github.com/guillaumeboileaupro/RALPS/pull/53) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

## P08 - SIMD

Dependencies: P07; target crates/ralps-cpu.

- [x] P08.1 Profile scalar path
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for profile scalar path.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `70a8f96` plus the P08.1 changes: the program `scalar_profile` and the module
  `profile.rs` are in `crates/ralps-bench`, like the scaling measurements. The code of the sort did not change.
  `crates/ralps-bench/tests/recursion_profile.rs` (2 tests) checks that the profiled recursion has the splits
  and leaves of `sort_block`, that its parts do not overlap, and the parts of one split.
  The raw times are in `docs/validation/p08-1-profile-1m.jsonl` and `p08-1-profile-10m.jsonl`, and the
  report is `docs/research/15-scalar-profile.md`. The count and the scatter take 76% to 86% of the time.
  Finding the bin of a known cell costs as much as finding the cell, and the second level of the recursion
  costs more than it saves. The score divides the cost of small nodes by workers that do not process them.
  The tests detected 10 of 10 deliberate errors in a copy of the crates.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (284 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. Branch and cache misses were not measured, because the system
  does not allow `perf`.
  P08.6 was added to the plan, because no task covered the correction of the score for small nodes.
  Applied benchmark protocol, architecture review and definition-of-done procedures.
  [PR #55](https://github.com/guillaumeboileaupro/RALPS/pull/55) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P08.2 Detect ISA at runtime
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for detect isa at runtime.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `88ff2a2` plus the P08.2 changes: `Isa`, `SupportedIsa` and `UnsupportedIsa` are in
  `crates/ralps-cpu/src/isa.rs`. `SupportedIsa::detect` returns the fastest supported set, AVX2 or scalar. An
  unsupported request is an error and is never replaced silently. Three unit tests check the choice and the requests
  with simulated processors, and `crates/ralps-cpu/tests/isa_detection.rs` (3 tests) compares the detection with
  `/proc/cpuinfo`. The sort does not use the detected set yet.
  The machine has AVX2, so the real detection was not run on a processor without it. `cargo check` of
  `ralps-cpu` passed for `aarch64-linux-android` and `i686-linux-android`. AVX-512 and NEON have no value,
  because no machine here can test them.
  The tests detected 9 of 9 deliberate errors in a copy of the crates.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (290 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0.
  Blocker for the vector code of P08.3: every crate forbids unsafe code, and Rust 1.98.0 needs an `unsafe` block to call an
  AVX2 function after the detection. The table and the faster scalar search of P08.3 do not need it.
  Applied architecture review and definition-of-done procedures.
  [PR #56](https://github.com/guillaumeboileaupro/RALPS/pull/56) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P08.3 Implement optimized membership
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement optimized membership.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `9c9baa9` plus the P08.3 changes: the membership is in `crates/ralps-core`, because the
  grid and the sequential recursion use it, and `ralps-cpu` uses it unchanged. `Partition::bin_of_cell` reads a table
  of one bin per cell. A region grid with enough cells has an index of buckets on the distance of a key to the region
  minimum, and the search counts the few boundaries of the bucket without branches. `MemoryPlan` counts both tables.
  `crates/ralps-core/tests/cell_index.rs` (3 tests) compares the cells with a direct count for integers and floats,
  with boundaries and their neighbours, and a unit test checks the order of the buckets. `memory_bounds.rs` measures
  the new tables against the model.
  The report is `docs/research/16-cell-search.md`. In the kept run on 1,000,000 keys, the scatter takes about half as
  long and the recursion is 12% to 41% faster, but still 3.6 to 6.9 times slower than the standard sort on random
  inputs. No run on 10,000,000 keys met the rule on other programs, and the rejected run is reported as an indication.
  The tests detected 12 of 13 deliberate errors in a copy of the crates. The other one changes only the speed.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (294 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0.
  Not done: keeping the cells of the count for the scatter, which needs 2 to 4 bytes per key, and vector code, which
  needs `unsafe` code.
  Applied benchmark protocol, numeric correctness, architecture review and definition-of-done procedures.
  [PR #58](https://github.com/guillaumeboileaupro/RALPS/pull/58) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P08.4 Test scalar equivalence
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for test scalar equivalence.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `0f2e0c1` plus the P08.4 changes: no vector code exists yet, so the optimized scalar
  searches of P08.3 are compared with the bisection they replaced. `crates/ralps-bench/tests/scalar_equivalence.rs`
  (3 tests) checks the cell of every key counted by the recursion against a bisection, then compares the output, the
  leaves and the totals with the sequential and parallel recursions and the reference sort. It covers u32, u64,
  i32, i64, f32 and f64 keys, 11 distributions in 2 orders of 20,000 keys, and grids of 16 and 256 intervals with
  the fallback grids. For u32, i32 and f32 keys, 2.4 to 2.5 million searches with an index and 66,000 to 93,000
  without one were compared. The test requires more than 2,000,000 and 20,000 for each key type.
  The test detected 7 of 9 deliberate errors in the searches and the bin table. The other 2 keep the buckets in
  order, so they change only the size of the index, and the unit test of the buckets detects one of them.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (297 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0. The sort code did not change.
  Applied numeric correctness, architecture review and definition-of-done procedures.
  [PR #59](https://github.com/guillaumeboileaupro/RALPS/pull/59) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

- [x] P08.5 Measure cache NUMA and bandwidth
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for measure cache numa and bandwidth.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `50e8c25` plus the P08.5 changes: the program `cache_profile` and the module `cache.rs`
  are in `crates/ralps-bench`, like the other measurements. The code of the sort did not change.
  `crates/ralps-bench/tests/memory_passes.rs` (2 tests) runs the passes with 1 to 8 threads, several chunk sizes,
  fewer keys than threads, constant keys and no key. Each measurement compares the copy and the parallel scatter
  with their expected outputs. The raw times are in `docs/validation/p08-5-cache-bandwidth.jsonl`, and the report is
  `docs/research/18-cache-bandwidth.md`. On one thread, the count and the scatter take 9 to 12.5 ns per key from
  32 KiB to 128 MiB, so the search limits them, not the memory. A copy reaches about 16 GB/s. With 12 threads, the
  scatter takes 2.25 ns per key, about half the speed of a copy. NUMA was not measured, because this laptop has one
  memory node. Cache misses were not measured, because the system does not allow `perf`.
  The tests detected 3 of 4 deliberate errors in a copy of the crates. The other one cuts the keys into one part more
  than the threads, which changes only the number of threads of the read and the copy. After the kept run, the target
  of the copy starts with the keys in reverse order, so that a copy that writes nothing is detected. The timed code did
  not change.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (302 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0.
  Applied benchmark protocol, architecture review and definition-of-done procedures.
  [PR #61](https://github.com/guillaumeboileaupro/RALPS/pull/61) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review of `0e6cd90` had no findings. The later commit `d049dec` only
  corrected the documentation after a self-review. CUDA was not run.

- [x] P08.6 Score small nodes with their real workers (before P08.5)
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for the workers of each node in the score.
  - [x] Implement or document the contract in crates/ralps-core and crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `de64331` plus the P08.6 changes: `CostModel::for_node` keeps every worker in the score
  of a node above the overload limit of its block, and gives one worker to the other nodes, which are single tasks
  in the parallel schedule. The recursion scores each node with it. Two tests in `cost_score.rs` and one unit test of
  `recursion.rs` check a small node scored with one worker and a large node with all of them. Two earlier tests
  assumed the old rule and were adapted. The output, the leaves and the totals of the sequential and parallel
  recursions stay equal, which `scalar_equivalence.rs` and `parallel_recursion.rs` check.
  The report is `docs/research/17-node-workers.md`. In the kept runs, only the root is split, and the sort is 5% to
  56% faster on one thread, but still 2.4 to 6.5 times slower than the standard sort on random inputs. The children
  are still counted before they are refused.
  The tests detected 6 of 6 deliberate errors in a copy of the crates.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` with and
  without `--all-features`, `cargo test --workspace` (300 tests total),
  `python3 -m unittest discover -s experiments` (5 tests) and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0.
  Blocker for a later task: no task covers refusing a node before its count when its score cannot pay.
  Applied benchmark protocol, numeric correctness, architecture review and definition-of-done procedures.
  [PR #60](https://github.com/guillaumeboileaupro/RALPS/pull/60) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review had no findings. CUDA was not run.

## P09 - GPU

Dependencies: P05; target crates/ralps-gpu.

- [x] P09.1 Verify CUDA toolchain
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for verify cuda toolchain.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `50e8c25` plus the P09.1 changes: `probe` in `crates/ralps-gpu` runs `nvcc --version`
  and `nvidia-smi --query-gpu=driver_version,compute_cap --format=csv,noheader`, and reports the compiler and the
  devices separately. A missing program, a program that fails, an unexpected output and a driver without a device
  are distinct errors. It reads versions only and starts no kernel. No minimum version is required, because the
  bindings are chosen in P09.2. The program `cuda_check` prints the result and exits with status 2 when a part is
  missing. `crates/ralps-gpu/tests/toolchain_contract.rs` (5 tests) checks recorded outputs of a complete toolchain,
  of missing parts, of a driver without a device and of malformed versions, and runs real missing and failing
  programs. No test needs CUDA. The tests detected 3 of 4 deliberate errors in a copy of the crate; the fourth
  removed a check that `parse` already made, which was then removed.
  `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` with and without
  `--all-features`, `cargo test --locked --workspace` (305 tests total), `python3 -m unittest discover -s experiments`
  (5 tests), `python3 scripts/source_layout_guard.py` and `python3 scripts/phase_guard.py` each exited 0 with Rust
  and Cargo 1.98.0.
  Hardware result: NOT RUN. On the development laptop `cuda_check` exits with status 2: `nvcc` and `nvidia-smi` are
  not found, and the only display device is an Intel UHD Graphics, with no `/dev/nvidia*` and no `/usr/local/cuda`.
  Raw output: `docs/validation/p09-1-cuda-toolchain.txt`.
  Blocker: P09.2 to P09.6, and P10 to P12 through their dependencies, need a machine with an NVIDIA device and the
  CUDA toolchain, where `cuda_check` exits with status 0. DEV_PLAN.md stops P09 while the hardware is unavailable.
  [PR #62](https://github.com/guillaumeboileaupro/RALPS/pull/62) is merged. The source-layout, tests and
  phase-order checks passed, and the Codex review of `b6eab34` had no findings after the roadmap fix.
  CUDA was not run.
  Decision after the merge, on 2026-12-23: the owner chose wgpu over Vulkan on the Intel UHD Graphics for the GPU
  tasks, which lifts the blocker above. The former P09.2 to P09.6 are now P09.3 to P09.7, after the new task P09.2,
  and the comparison with CUB became a comparison with the CPU baselines. See DEV_PLAN.md.

- [x] P09.2 Verify wgpu adapter
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for verify wgpu adapter.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `7c4e2d4` plus the P09.2 changes: `ralps-gpu` depends on wgpu 31.0.1 with the features
  `std`, `vulkan` and `wgsl` only. `choose` picks an adapter with `SHADER_INT64`, discrete first, then integrated,
  virtual, of unknown type and software, and the first listed among equals. `Requirement::Hardware` refuses software
  adapters and adapters of unknown type, so a result on llvmpipe is never a hardware result. `open` requests a device
  with `SHADER_INT64` and all the limits of the adapter, and `check_int64` adds 1 to u64 keys on the GPU, including a
  carry out of the low 32 bits and the wrap of `u64::MAX`, and compares with the processor. `dispatch_size` refuses
  keys that do not fit in the workgroups of one dimension, one storage binding or one buffer of the device, and wgpu
  validation and memory errors are returned in error scopes instead of panicking, as the Codex review asked. A wait
  for the driver or the GPU stops after 10 s with an error. The program `gpu_check` lists the adapters, runs the check and exits with
  status 2 when no adapter can be used. It prints no bus address.
  `crates/ralps-gpu/tests/adapter_contract.rs` (4 tests, no GPU) checks the choice and the dispatch limits on
  described adapters. `crates/ralps-gpu/tests/gpu_device.rs` (2 tests, ignored by default) runs 0 to 100,003 keys on
  the hardware adapter and on llvmpipe, and one key more than a dispatch allows, which is an error after which the
  device still works. The tests detected 7 of 7 deliberate errors in a copy of the crate.
  `tests/workspace_boundaries.rs` now lists the 86 external packages of the GPU backend apart from the 6 of the CPU
  backend. All come from crates.io under MIT, Apache-2.0, Zlib, BSD-2-Clause, ISC or Unicode-3.0 licenses, and
  `cargo audit` (1,691 advisories, 114 packages) exited 0.
  `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` with and without
  `--all-features`, `cargo test --locked --workspace` (311 passed, 2 ignored), `python3 -m unittest discover -s
  experiments` (5 tests), `python3 scripts/source_layout_guard.py` and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0.
  Hardware result: PASS. `gpu_check` chose the Intel UHD Graphics (CML GT2), integrated, Mesa 23.2.1, with
  `SHADER_INT64`, storage bindings and buffers of 2,047 MiB, 64 KiB of workgroup storage, 1,024 invocations per
  workgroup and 65,535 workgroups per dimension, and the u64 check passed. llvmpipe has storage bindings of 128 MiB and 32 KiB of workgroup storage. The
  two ignored tests passed on both adapters. Raw output: `docs/validation/p09-2-wgpu-adapter.txt`.
  Limitation: CI runners have no Vulkan adapter, so CI runs only the 4 tests without GPU. CI now runs
  `cargo fetch --locked` before the tests, because the boundary tests read the packages of every target offline.
  [PR #65](https://github.com/guillaumeboileaupro/RALPS/pull/65) is merged. The source-layout, tests and
  phase-order checks passed. The Codex review of `95fbae1` found that a dispatch beyond the workgroup limit of the
  device panicked; `9fc60c8` fixed it, and the Codex review of `9fc60c8` had no findings. CUDA was not run.

- [x] P09.3 Implement device bounds and histograms
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement device bounds and histograms.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `1e8b977` plus the P09.3 changes: `device_bounds` and `device_histogram` in
  `crates/ralps-gpu` work on the ordered encoding of the keys, a u64 whose order is the total order, so one pair of
  shaders serves the six key types. `OrderedRegions::of` finds the first encoding of each region of a type by binary
  search, and stops with a panic if the regions do not ascend. The bounds shader reduces the smallest and largest key
  of each region in each workgroup of 128 keys, and the processor merges these results into `Bounds`. The histogram
  shader finds the region and then the cell of each key with the binary search of `RegionGrid::cell_of`, a boundary
  belonging to the cell above it, and adds 1 to a u32 counter with an atomic operation. A key outside the grid is
  `GpuError::KeyOutsideBounds`, and no histogram is returned. A dispatch uses rows of workgroups when one dimension is
  not enough, and `grid_shape` refuses keys beyond the workgroups, the storage binding or the buffer of the device.
  `crates/ralps-gpu/tests/histogram_contract.rs` (3 tests, no GPU) checks the regions of the six key types, the shape
  of a dispatch and the flat grid. `crates/ralps-gpu/tests/gpu_histogram.rs` (2 tests, ignored by default) compares
  the bounds and the counts with `Bounds::of` and `Histogram::count` for u64, u32, i64, i32, f64 and f32 keys from
  random bits, which include NaNs, infinities, both zeros and subnormals, for 0 to 100,003 keys and 1,000 equal keys,
  then a key outside the grid and a grid without cells. On the hardware adapter it also counts 16,776,961 u64 keys,
  which need two rows of workgroups. The tests detected 7 of 7 deliberate errors in a copy of the crate; one of them
  first made the region search loop forever, which the ascending check now turns into a failure.
  `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` with and without
  `--all-features`, `cargo test --locked --workspace` (314 passed, 4 ignored), `python3 -m unittest discover -s
  experiments` (5 tests), `python3 scripts/source_layout_guard.py` and `python3 scripts/phase_guard.py` each exited 0
  with Rust and Cargo 1.98.0.
  Hardware result: PASS. The 4 ignored GPU tests passed on the Intel UHD Graphics and on llvmpipe in 4.7 s in release
  mode. Raw output: `docs/validation/p09-3-device-histograms.txt`.
  Limitations: the processor converts the keys to their ordered encoding before the upload. The bounds of the
  workgroups are merged on the processor. The counters are global atomics without workgroup privatization, so a hot
  cell is contended. No time is measured yet, and CI runs only the tests without GPU.
  CI evidence: PR #67 at `6bf3559` passed phase-order, source-layout and tests, and was merged as `ccfa2d7`.
  Codex did not review it: the Codex usage limit for code reviews was reached, and the merge was approved without
  that review. CUDA was not run.

- [x] P09.4 Implement scans and scatter
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement scans and scatter.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `ccfa2d7` plus the P09.4 changes: `device_exclusive_scan` in `crates/ralps-gpu` gives
  the exclusive prefix sums of u64 values modulo 2^64. Each workgroup scans 256 values in shared memory, and the
  totals of the workgroups are scanned the same way, level after level, on one command encoder. `device_scatter`
  moves the keys of a block into the bins of a `Partition` of its grid, in the stable order of `ralps_core::scatter`
  with one chunk. The keys are cut into tiles of 2,048 keys. In each round of 256 keys, the rank of a key is the
  number of keys of its bin before it in the round plus a counter of the bin in shared memory, so the order is
  stable without atomic operations. The exclusive scan of the counts of each bin in each tile, bin after bin, gives
  the first position of each tile in each bin, as `WorkerOffsets` does, and a last pass writes each key there. The
  cell search of the histogram shader is now shared by both shaders. A key outside the grid is
  `GpuError::KeyOutsideBounds`, a partition that does not group the cells of the grid is
  `GpuError::PartitionMismatch`, and more than 4,096 bins are `GpuError::TooManyBins`.
  `crates/ralps-gpu/tests/gpu_scatter.rs` (2 tests, ignored by default) compares the scan with a sequential sum for
  0 to 300,001 values, values that wrap and zeros, and the scatter with `ralps_core::scatter` for the six key types,
  with one bin per cell, one bin per seven cells and one bin, for 0 to 524,289 keys, 5,000 equal keys and 10,000
  NaNs whose payload shows the order. On the hardware adapter it also scans and scatters 16,776,961 u64 keys.
  The tests detected 9 of 9 deliberate errors on llvmpipe.
  Blocker found and fixed: on the Intel UHD Graphics, one rank dispatch over 16,776,961 keys took about 2 s, and
  i915 reset the context after its preemption timeout of 640 ms (`GPU HANG` in the kernel log), so the device was
  lost and wgpu panicked in `Device::poll`. The rank pass now uses dispatches of at most 256 tiles, and `run` turns
  a panic of `poll` into `GpuError::Check`. Five runs then passed with no reset in the kernel log.
  `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` with and without
  `--all-features`, `cargo test --locked --workspace` (314 passed, 6 ignored), `python3 -m unittest discover -s
  experiments`, `python3 scripts/source_layout_guard.py` and `python3 scripts/phase_guard.py` each exited 0 with
  Rust and Cargo 1.98.0.
  Hardware result: PASS. The 6 ignored GPU tests passed on the Intel UHD Graphics and on llvmpipe in release mode.
  Raw output: `docs/validation/p09-4-scans-scatter.txt`.
  Limitations: the rank costs 256 comparisons in shared memory per key, a partition holds at most 4,096 bins, and the
  counts take 8 bytes per bin and tile. The keys are converted to their ordered encoding on the processor. The scan
  and place passes are not split, which was enough for 16,776,961 keys. No time is measured yet, and CI runs only
  the tests without GPU.
  CI evidence: PR #68 at `a529ac0` passed phase-order, source-layout and tests, and was merged as `f00dc66`.
  Codex did not review it: the Codex usage limit for code reviews was reached, and the merge was approved without
  that review. CUDA was not run.

- [x] P09.5 Implement leaf sorting
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement leaf sorting.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `f00dc66` plus the P09.5 changes: `device_sort_leaves` in `crates/ralps-gpu` sorts each
  leaf of a block in place in the order of `SortKey::total_order`, and leaves the other keys unchanged. One workgroup
  sorts one leaf with a bitonic network in shared memory, on the ordered encodings padded with the largest encoding
  up to a power of two. `leaf_capacity` is the largest power of two of encodings that fits in shared memory beside
  the length of the leaf: 4,096 keys on the Intel UHD Graphics and 2,048 on llvmpipe. `check_leaves` refuses leaves
  that descend, overlap or end past the keys (`GpuError::InvalidLeaves`) and leaves longer than the capacity
  (`GpuError::LeafTooLarge`) before any GPU work, so the keys are unchanged after an error. Dispatches hold at most
  512 leaves, below the preemption timeout found in P09.4.
  `crates/ralps-gpu/tests/leaf_contract.rs` (2 tests, no GPU) checks the capacity and the leaf checks.
  `crates/ralps-gpu/tests/gpu_leaves.rs` (2 tests, ignored by default) compares the leaves with `reference_sort` bit
  for bit for the six key types, for leaves of 0 to the capacity keys with gaps between them, equal keys, few
  distinct keys and special floats, then the errors, 1,025 leaves in three dispatches and 65,536 leaves in two rows
  of workgroups. On the hardware adapter it also sorts 16,777,216 u64 keys in leaves of 4,096 keys.
  The tests detected 9 of 9 deliberate errors on llvmpipe.
  `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` with and without
  `--all-features`, `cargo test --locked --workspace` (316 passed, 8 ignored), `python3 -m unittest discover -s experiments`,
  `python3 scripts/source_layout_guard.py` and `python3 scripts/phase_guard.py` each exited 0 with Rust and Cargo
  1.98.0.
  Hardware result: PASS. The 8 ignored GPU tests passed on the Intel UHD Graphics and on llvmpipe in release mode,
  with no GPU reset in the kernel log. Raw output: `docs/validation/p09-5-leaf-sorting.txt`.
  Limitations: a leaf longer than the capacity is refused, and the CPU recursion can give longer leaves, for example
  with `small_node_keys` above 4,096 or a leaf of `LeafReason::MemoryBudget`. A bitonic network does
  O(n log^2 n) comparisons. The keys are converted to their ordered encoding on the processor. No time is measured
  yet, and CI runs only the tests without GPU.
  CI evidence: PR #69 at `e373f0c` passed phase-order, source-layout and tests, and was merged as `0105036`.
  Codex did not review it: the Codex usage limit for code reviews was reached, and the merge was approved without
  that review. CUDA was not run.

- [x] P09.6 Test device bitwise equivalence
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for test device bitwise equivalence.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `0105036` plus the P09.6 changes: `device_sort` in `crates/ralps-gpu` sorts a block in
  the order of `SortKey::total_order` with the passes of P09.3 to P09.5. The processor drives the recursion: each
  node longer than a leaf gets its bounds and the counts of its union grid on the GPU, is scattered into one bin per
  cell, and its bins longer than a leaf are split again; all the leaves are then sorted in one call. A node whose
  keys are all equal is already sorted. When one cell holds every key of a node, the cells of the leading 8-bit
  radix digit (`radix_candidates`) take the place of the union grid, so every child is shorter than its node; if
  they did not split it, the sort would return `GpuError::Check` instead of looping. Keys beyond one buffer of the
  device are `GpuError::TooLarge` before any copy, and the keys are written back only after every pass succeeded.
  `crates/ralps-gpu/tests/gpu_sort.rs` (2 tests, ignored by default) compares `device_sort` with `reference_sort`
  bit for bit for the six key types: 0, 1, 2, capacity, capacity + 1 and 3 capacity + 7 random keys, then 200,003
  keys on llvmpipe and 1,000,003 on the Intel UHD Graphics, random, sorted, reversed, all equal and two values, and
  clustered integers, clustered floats with zeros, NaNs and infinities, NaNs that differ only in their payload
  (which need the radix cells), subnormals and a few heavy keys. On llvmpipe it also checks that keys beyond one
  binding are `TooLarge` and stay unchanged. Each test stops as NOT RUN with less than 3 GiB of memory available.
  The tests detected 5 of 5 deliberate errors on llvmpipe, among them a sort without the radix cells, which
  recursed until the timeout.
  Blocker found: a first hardware run that also sorted 16,777,216 u64 and f64 keys, started with about 2 GiB of
  memory available, ended at 15:06 with the OOM killer closing VS Code; no GPU reset was logged. The test process
  held about 550 MB, and the buffers of the integrated GPU take main memory too. The 16,777,216-key cases were
  removed, the memory guard was added, and the run was repeated: peak resident memory 147 MiB, lowest available
  memory 4.0 GiB, no GPU reset and no OOM in the kernel log.
  `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` with and without
  `--all-features`, `cargo test --locked --workspace` (316 passed, 10 ignored), `python3 -m unittest discover -s experiments`,
  `python3 scripts/source_layout_guard.py` and `python3 scripts/phase_guard.py` each exited 0 with Rust and Cargo
  1.98.0.
  Hardware result: PASS. The 10 ignored GPU tests passed on the Intel UHD Graphics and on llvmpipe in release mode.
  Raw output: `docs/validation/p09-6-device-sort.txt`.
  Limitations: every pass converts the keys, uploads them and reads them back, so a node costs several transfers
  and copies; the encodings do not stay on the GPU between passes. The partition is one bin per cell, without the
  cost model of the CPU sort. Leaves are limited by `leaf_capacity`. The hardware tests of P09.4 and P09.5 still use
  16,777,216 keys without the memory guard; they passed with about 4.5 GiB available. No time is measured yet (P09.7), and CI runs
  only the tests without GPU.
  CI evidence: PR #70 at `322d92e` passed phase-order, source-layout and tests, Codex reviewed it with no finding,
  and it was merged as `862d435`. Correction from P09.7: the radix cells do not split a node of two adjacent
  encodings, so the claim above that every child is shorter than its node was false; P09.7 fixes it. CUDA was not run.

- [x] P09.7 Compare CPU baselines
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for compare cpu baselines.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `862d435` plus the P09.7 changes: the program `gpu_baselines` of `ralps-bench`, behind
  the new `gpu` feature so that default builds do not need wgpu, times the standard sort, the sequential recursion,
  the parallel recursion on every thread and `device_sort` on the six u64 inputs of `worker_scaling`. Each GPU output
  is compared with the standard sort outside the timing. The program exits with status 2 and measures nothing when no
  hardware adapter has `SHADER_INT64` or when a size does not leave 3 GiB of memory after 256 bytes per key
  (`gpu_run_fits`); `crates/ralps-bench/tests/gpu_memory_guard.rs` (2 tests, no GPU) checks this guard. The
  environment line now also records changes in `crates/ralps-gpu`.
  Result on 1,000,000 keys, commit `763c4cc` with no change in the measured code: the GPU sort takes 21 to 487 ms,
  9 to 33 times the standard sort (470 times on sorted keys), and is slower than the sequential recursion on every
  input; the parallel recursion on 12 threads is 1.4 to 1.6 times faster than the standard sort on uniform and
  log-uniform keys. Every pass converts, uploads and reads back the keys. Raw output:
  `docs/validation/p09-7-gpu-baselines-1m.jsonl` and `.md`; analysis: `docs/research/19-gpu-baselines.md`.
  Blocker found and fixed: the first run stopped on the log-uniform input with `the radix cells did not split a node
  of distinct keys`. A node of two adjacent encodings has no boundary strictly between its bounds, so no grid splits
  it. `device_sort` now fills such a node on the processor and takes the radix cells up to the encoding below the
  largest key. `crates/ralps-gpu/tests/gpu_sort.rs` adds adjacent u64, f64 and i64 keys, an adjacent child and three
  consecutive u32 values; 2 of 2 deliberate errors in the fix were detected on llvmpipe.
  Memory: two runs were stopped as NOT RUN while other programs left 1.9 to 2.8 GiB available, until two Java
  processes were stopped at the request of the user. During the measurement the lowest available memory was 4.1 GiB,
  with no GPU reset and no OOM in the kernel log.
  `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` with and without
  `--all-features`, `cargo test --locked --workspace` (318 passed, 10 ignored), `python3 -m unittest discover -s
  experiments`, `python3 scripts/source_layout_guard.py` and `python3 scripts/phase_guard.py` each exited 0 with
  Rust and Cargo 1.98.0.
  Hardware result: PASS. The 10 ignored GPU tests passed on the Intel UHD Graphics and on llvmpipe in release mode.
  Raw output: `docs/validation/p09-7-gpu-tests.txt`.
  Limitations: one size and u64 keys only; one laptop with an integrated GPU; no CUDA, CUB or Onesweep baseline.
  CI evidence: PR #71 at `eab789b` passed phase-order, source-layout and tests, Codex reviewed it with no finding,
  and it was merged as `1d778f7`. CUDA was not run.

## P10 - Hybrid

Dependencies: P07 P09; target crates/ralps-gpu.

- [x] P10.1 Track device residency
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for track device residency.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.

  Local evidence on baseline `4bffb73` plus the P10.1 changes: `Residency` in `crates/ralps-gpu` records, as
  disjoint ranges (`RangeSet`), which keys of a block are current on the host and which on the device. `stale` gives
  the parts of a range to copy before reading it on one side, `copied_to` records a copy and refuses one from a side
  whose keys are stale (`ResidencyError::Stale`), and `written` makes the other copy stale; a range outside the keys
  is `ResidencyError::OutOfBounds`, and the residency is unchanged after an error. `DeviceKeys` keeps the ordered
  encodings in one buffer of the device, uploads only the stale keys (`to_device`), reads back only the stale keys
  in one submission (`to_host`, `host`, `host_mut`, `into_keys`) and counts bytes, writes, readbacks and passes in
  `Transfers`. `DeviceKeys::sort_leaves` runs the leaf sort of P09.5 on the resident buffer through the new
  `LeafPlan`, which `device_sort_leaves` now uses too. `device_sort` does not use `DeviceKeys` yet.
  `crates/ralps-gpu/tests/residency_contract.rs` (5 tests, no GPU) compares 20 random sequences of 400 operations
  with a model of one flag per key and side, and checks bounds, stale copies and the merging of ranges.
  `crates/ralps-gpu/tests/gpu_resident.rs` (2 tests, ignored by default) checks on u64, i32, f64 and f32 keys that
  the leaves equal `reference_sort` bit for bit, that only the keys of the leaves are uploaded and read back, that a
  second pass uploads nothing, that a write on the host makes only its range stale, and the errors. The tests
  detected 7 of 7 deliberate errors; an eighth mutation, `position = kept.end` in `RangeSet::missing`, is equivalent
  because the kept ranges ascend.
  `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` with and without
  `--all-features`, `cargo test --locked --workspace` (323 passed, 12 ignored), `python3 -m unittest discover -s
  experiments`, `python3 scripts/source_layout_guard.py` and `python3 scripts/phase_guard.py` each exited 0 with
  Rust and Cargo 1.98.0.
  Hardware result: PASS. The 12 ignored GPU tests passed on the Intel UHD Graphics and on llvmpipe in release mode,
  in two runs: first `gpu_device` and `gpu_resident` on both adapters and the others on llvmpipe, while other programs
  left 2.8 GiB of memory available; then, after `ng serve` and ChatGPT were stopped at the request of the user,
  `gpu_histogram`, `gpu_scatter`, `gpu_leaves` and `gpu_sort` on both adapters, starting with 4.4 GiB available, with
  a watchdog that would have stopped them below 1.5 GiB. The lowest available memory was 2.7 GiB, with no GPU reset
  and no OOM in the kernel log. Raw output: `docs/validation/p10-1-device-residency.txt`.
  Limitations: only the leaf sort runs on resident keys; the bounds, histogram and scatter passes still upload and
  read back their keys. Transfers are counted, not timed (P10.2). CI runs only the tests without GPU.
  CI evidence: PR #73 at `8fdcce7` passed phase-order, source-layout and tests, Codex reviewed it with no finding,
  and it was merged as `1f994e3`. CUDA was not run.

- [x] P10.2 Estimate transfer and launch costs
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for estimate transfer and launch costs.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `costs.rs` times copies and submissions and fits `LinearCost` (at least 2 sizes, positive slope, else
  `CostError`); `GpuDevice::counters` counts the submissions, pipelines, bytes and recording and waiting time of the
  passes; a transfer one buffer cannot hold is `GpuError::TooLarge`. `cost_contract` passes and kills 10 of 11 mutants (1 equivalent); all the GPU tests pass on the Intel UHD
  and llvmpipe ([raw output](docs/validation/p10-2-gpu-tests.txt)). `gpu_costs` at `88ea3b0`
  ([raw](docs/validation/p10-2-gpu-costs-1m.jsonl)): one wait costs 0.1 to 2 ms, copies over 1 MiB run at 0.8 to
  1.2 GB/s, and copies and launches explain about 70 of the 250 ms of `device_sort` for 1,000,000 keys; 152 ms is
  waiting for the device ([note](docs/research/20-gpu-costs.md)). Not done: device timestamps, CUDA, an idle desktop.
  CI evidence: PR #74 at `ce9681a` passed phase-order, source-layout and tests; Codex found 3 P2 issues at `e0551f1`,
  fixed in `ee92683`, then reviewed `ce9681a` with no finding, and it was merged as `f8e8b96`.

- [x] P10.3 Check VRAM and scratch
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for check vram and scratch.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `DeviceMemoryPlan` bounds the device bytes of one `device_sort` (largest pass, staging copies,
  readbacks, allocator slack) and refuses keys, counts or grid boundaries beyond one binding (`TooLarge`); `check` refuses a plan
  above the bytes available (`OutOfMemory`). `GpuDevice::peak_device_bytes` samples the allocator report of wgpu at
  each submission. `memory_contract` passes and kills 13 of 14 mutants. At `409760d`, on the Intel UHD and llvmpipe,
  every input stayed within the plan (55 to 76 % of it, 58 to 64 bytes per key at 1,000,003 keys) and all the GPU
  tests pass ([raw output](docs/validation/p10-3-gpu-memory.txt), [note](docs/research/21-gpu-memory.md)).
  Not done: host memory in the plan, the budget of the adapter (needs unsafe code), a discrete GPU, CUDA.
  CI evidence: PR #75 at `942b8d9` passed phase-order, source-layout and tests; Codex found 1 P2 issue at
  `dd87512` (grid boundaries beyond one binding), fixed in `8716c1b`, then reviewed `4d7432d` with no finding, and it
  was merged as `2082e57`.

- [x] P10.4 Implement routing and fallback
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for implement routing and fallback.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `choose_route` checks a device, the plan of P10.3, the bytes available, then a strictly lower GPU cost
  line, and gives the reason of a CPU route; `sort_routed` and `hybrid_sort` sort on the CPU the keys that a failed
  GPU sort left unchanged. `route_contract` passes and kills 11 of 11 mutants. At `59ba218`, `gpu_route` routes and
  sorts u64, f64 and i32 keys as expected on the Intel UHD and llvmpipe, equal to `reference_sort`, and all the GPU
  tests pass ([raw output](docs/validation/p10-4-routing.txt), [note](docs/research/22-gpu-routing.md)). With the
  laptop costs the GPU is never chosen. Not done: a real device failure (only a fake one), CUDA.
  CI evidence: PR #76 at `e8b42c2` passed phase-order, source-layout and tests, Codex reviewed it with no finding,
  and it was merged as `59544e5`.

- [x] P10.5 Measure crossover
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for measure crossover.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `crossover` gives where the GPU line is strictly below the CPU line (never, always, above or below a
  size); `crossover_contract` agrees with `choose_route` on 2,000 random pairs of lines and kills 7 of 7 mutants
  ([raw output](docs/validation/p10-5-crossover-checks.txt)). `gpu_crossover` at `40b27eb`
  ([raw](docs/validation/p10-5-gpu-crossover.jsonl)): from 256 to 2,097,152 uniform u64 keys, the GPU is slower than
  the standard sort and the parallel recursion in 16 of 16 comparisons, so there is no crossover on this laptop
  ([note](docs/research/23-gpu-crossover.md)). Blockers recorded: the GPU time jumps from about 230 to 1,170 ms near
  1,048,576 keys (a second level of 316 submissions), and a line fitted over all sizes misroutes small blocks
  (router and measurement agree in 8 of 16). Not done: other inputs, a discrete GPU, CUDA.
  CI evidence: PR #77 at `2b6e9d7` passed phase-order, source-layout and tests. Codex did not review it: its usage
  limit was reached, and it was merged without review as `33fa0a3` at the user's request.

## P11 - Benchmarks

Dependencies: P03 P08 P10; target crates/ralps-bench.

- [x] P11.1 Run correctness matrix
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for run correctness matrix.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `run_cell` checks each output with `check_sorted` and against the bits of `reference_sort`, and fails a
  cell on an error or a panic; `correctness_matrix` runs the sequential recursion, the parallel recursion with 1 to
  12 workers (two grid configurations), `device_sort` and `hybrid_sort` on 6 key types, 11 distributions, 3 orders
  and 8 sizes from 0 to 1,000,000 keys. `tests/correctness_matrix.rs` catches unsorted outputs, lost keys, -0.0 after
  0.0, changed NaN payloads, errors and panics, and kills 7 of 7 mutants. At `2119d06` on the Intel UHD laptop:
  22,176 cells, 0 failures ([raw](docs/validation/p11-1-correctness-matrix.jsonl.gz),
  [checks](docs/validation/p11-1-correctness-checks.txt), [note](docs/research/24-correctness-matrix.md)).
  Not done: sizes above 1,000,000 keys (P11.2), external baselines, CUDA.
  CI evidence: PR #79 at `8760bb6` passed phase-order, source-layout and tests; Codex did not review it (usage limit
  reached); merged without review as `1d0c9e2` at the user's request.

- [x] P11.2 Run distribution and scaling matrix
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for run distribution and scaling matrix.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `scaling_matrix` times `std`, the sequential recursion and the parallel recursion with 1, 2, 4, 8 and 12
  workers on 13 u64 inputs (the 11 distributions, sorted and reverse) from 1,000 to 100,000,000 keys. Before each
  input `host_run_fits` checks that the estimated need leaves 3 GiB; an input that does not fit is recorded as not
  run. The estimate is 256 bytes per key with the default glibc allocator, whose thread arenas keep freed buffers, and
  64 with `MALLOC_ARENA_MAX=1`. `tests/scaling_matrix.rs` kills 10 of 10 mutants. At `a252f98` on the laptop, with one
  arena: 65 inputs measured, 0 failures, 100,000,000 keys not run. With 12 workers the recursion beats `std` at
  10,000,000 keys on 6 of 13 inputs (up to 1.71 times) and is 13 times slower on sorted keys; 1 to 12 workers give
  3.8 to 5.6 times. A control at 1,000,000 keys shows the allocator changes medians by a median factor of 1.03
  ([raw](docs/validation/p11-2-scaling-matrix.jsonl), [checks](docs/validation/p11-2-scaling-checks.txt),
  [note](docs/research/25-scaling-matrix.md)).
  Not done: 100,000,000 and 1,000,000,000 keys (memory), 16 to 64 workers (12 processors), other key types,
  confidence intervals (P11.5), presortedness detection.
  CI evidence: PR #80 at `ed1ae9b` passed phase-order, source-layout and tests; Codex did not review it (usage limit
  reached); merged without review as `61581ba` at the user's request.

- [x] P11.3 Run matched ablations
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for run matched ablations.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `ablation_sort` runs one recursion (local bounds, the leaf rules of the core, exact counts, a scatter by
  cell) with one of five grids: the union grid, linear splitting with local bounds, the geometric grid, sampled
  splitters and the prefix grid (the floating-point prefix grid on f64), each with about the cells of the union grid
  of the node. `ablation_matrix` times them beside `std` and RALPS on one thread. `tests/ablation_matrix.rs` kills
  17 of 19 mutants; the two survivors are unreachable guards. At `56aaf43` on the laptop, 1,000,000 u64 and f64 keys,
  13 inputs each: 0 failures. Sampled splitters are fastest on 14 of 26 inputs and at most 1.26 times the fastest
  grid; the union grid is fastest on 3 and up to 1.74 times slower; RALPS is 1.29 to 1.36 times slower than the
  fixed union grid in the median ([raw](docs/validation/p11-3-ablation-matrix.jsonl),
  [checks](docs/validation/p11-3-ablation-checks.txt), [note](docs/research/26-matched-ablations.md)).
  Not done: scheduling, routing and SIMD ablations (covered by P11.2 and P10.5, or no SIMD kernel), other sizes,
  parallel ablations, confidence intervals (P11.5). Sampled splitters merge repeated boundaries, so their match is
  approximate.
  CI evidence: PR #81 at `27948c5` passed phase-order, source-layout and tests; Codex did not review it (usage limit
  reached); merged without review as `226351b` at the user's request.

- [x] P11.4 Capture raw timings and hardware
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for capture raw timings and hardware.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `raw_timings` writes one JSON line per measured repetition (input, dtype, n, seed, SHA-256, sorter,
  workers, repetition, elapsed_ns, peak_bytes, valid) and header lines with the commit, compiler, build flags (from a
  build script), CPU topology, caches, RAM, governor, frequencies, DRM cards, wgpu adapters, VRAM and RAPL energy;
  values the system does not give are null with the reason. It then reads its output again and fails on a missing
  field, an invalid output, a missing line or a run that measured nothing. `tests/hardware_record.rs` kills 20 of 20
  mutants. At `e9fec2d` on the laptop: 1,820 repetition lines, 26 inputs of 1,000,000 u64 and f64 keys, 0 problems.
  The u64 medians are 0.84 to 1.31 times those of P11.2 (median 1.09). A first run refused every input for lack of
  memory and exited with status 0; fixed in `e9fec2d` ([raw](docs/validation/p11-4-raw-timings.jsonl),
  [checks](docs/validation/p11-4-raw-timings-checks.txt), [note](docs/research/27-raw-timings.md)).
  Not done: energy (RAPL needs root here), VRAM (integrated GPU), peak memory per sorter (the peak is per input),
  load balance per worker, confidence intervals (P11.5).
  CI evidence: PR #82 at `90a834b` passed phase-order, source-layout and tests. Codex reviewed it and raised one P2
  finding: the 64 MiB allocation of the peak-memory test was optimized away in release builds; fixed in `90a834b`
  with `black_box`. Merged as `918617f` at the user's request.

- [x] P11.5 Compute uncertainty
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for compute uncertainty.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `uncertainty` reads the raw timings of P11.4 again (`RawTiming::parse`) and gives each of the 182 cells
  its median, quartiles and a 95 % interval of order statistics of the median (exact binomial coverage, no shape
  assumed), and each sorter its speedup over `std` with a 95 % percentile bootstrap interval (10,000 resamples, seed
  42) and a verdict. It fails on a line that is not JSON, an unreadable, invalid, missing or repeated repetition
  (against the count of the header), a missing sorter or baseline, too few repetitions or an empty file.
  `tests/uncertainty.rs` kills 35 of 35 mutants. At `2a19cd2` and again at `49f882c`: 0 problems; scipy and
  numpy give the same intervals of the median in 182 of 182 cells and the same verdict in 156 of 156. With 12
  workers the recursion is faster than `std` on 5 u64 and 6 f64 inputs, slower on 6 and 5, undecided on 2 and 2.
  Only 45 of the 91 u64 medians of P11.2 lie inside these intervals, all 46 others below: the intervals of one run
  do not cover the drift between runs ([results](docs/validation/p11-5-uncertainty.jsonl),
  [checks](docs/validation/p11-5-uncertainty-checks.txt), [note](docs/research/28-uncertainty.md)).
  Not done: intervals between runs (one run per commit), correction for multiple comparisons, BCa or studentized
  intervals, other machines and sizes.
  CI evidence: PR #83 at `bda7df5` passed phase-order, source-layout and tests. Codex reviewed `667e21a` and raised
  two P2 findings: a cell that lost its last repetitions was accepted, and repetition lines with a space before the
  colon were skipped; both fixed in `49f882c`. Codex did not review the fix; merged as `2f2bfeb` at the user's
  request.

## P12 - Report

Dependencies: P11; target docs/research.

- [x] P12.1 Reproduce figures
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for reproduce figures.
  - [x] Implement or document the contract in docs/research.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `experiments/report_figures.py` (standard library only) draws four SVG figures with CSV tables in
  `docs/research/figures` from the checked-in P11.2, P11.3 and P11.5 files: speedup of 12 workers by size, speedups
  with 95 % intervals, the grid ablation and the drift between runs. Its manifest records the SHA-256 of every
  source and output; `--check` fails on a missing or changed source, a missing cell, or a file that is missing,
  unexpected or not reproduced byte for byte, and runs in CI through `experiments/test_report_figures.py`
  (11 tests, 16 of 16 mutants killed). At `da5c925`: 0 problems; the plotted values match an independent reading of
  the raw files and the numbers of the P11 notes. The figures were inspected as PNG files and corrected before the
  commit ([figures](docs/research/figures/), [checks](docs/validation/p12-1-figures-checks.txt),
  [note](docs/research/29-report-figures.md)).
  Not done: hover and dark versions (static SVG, the CSV files are the table view), figures of the analytical
  models and of the GPU phases, inspection in a browser.
  CI evidence: PR #85 at `20c4f13` passed phase-order, source-layout and tests (17 Python tests ran in CI);
  Codex reviewed it with no finding; merged as `98fc632` at the user's request.

- [x] P12.2 Analyze negative results
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for analyze negative results.
  - [x] Implement or document the contract in docs/research.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `experiments/negative_results.py` (standard library only) recomputes six negative findings from the
  checked-in raw files of P10.5, P11.2, P11.3 and P11.5 and writes them, with the SHA-256 of each source, between two
  markers of the note: the union grid is fastest on 3 of 26 inputs against 14 for sampled splitters; the recursion is
  slower than `std` on 26 of 26 cells on one thread and in 0 of 234 cells faster below 1,000,000 keys; 12 workers
  give 5 / 6 / 2 (u64) and 6 / 5 / 2 (f64) faster / slower / undecided; the GPU is slower at 8 of 8 sizes; 45 of 91
  medians of one run fall inside the intervals of the next. `--check` fails on a missing source or cell, a missing or
  repeated marker, or a table that differs, and runs in CI through `experiments/test_negative_results.py` (23 tests,
  25 of 25 mutants killed). At `a90e4cd`: 0 problems. Codex found that a lost cell was dropped from the counts; fixed
  in `81fb7d8`, which refuses it. The check found an error in the crossover note (20 to 280
  times slower; its table gives 14 to 276), corrected ([note](docs/research/30-negative-results.md),
  [checks](docs/validation/p12-2-negative-results-checks.txt)).
  Not done: the remedies the note proposes (a sampled third grid, a presortedness check, a size threshold, a smaller
  grid for cells just above the GPU leaf capacity) are not measured; the bandwidth answer is quoted from P08.5, not
  recomputed.
  CI evidence: PR #86 at `4fc73f8` passed phase-order, source-layout and tests. Codex reviewed `d6700b5` and raised
  one P2 finding: a lost cell was dropped from the counts instead of failing the check; fixed in `81fb7d8`. Codex did
  not review the fix; merged as `568b702` at the user's request.

- [x] P12.3 Review claims
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for review claims.
  - [x] Implement or document the contract in docs/research.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `docs/research/claims.json` registers 18 claims of the top documents, the GPU chapter, the experiment
  register and three notes, each with its exact text, a verdict, evidence and, for numbers, a check of
  `experiments/review_claims.py` that recomputes them from six raw files. `--check` fails when a claim left its
  document, a replaced text came back, a number differs, the raw files refute a claim, or the table of the note
  differs; it runs in CI through `experiments/test_review_claims.py` (31 tests, 34 of 34 mutants killed). At
  `20d235f`: 0 problems. 8 claims supported, 10 corrected: the README still called the GPU backend planned and
  quoted the first CPU measurements, and said 12 workers win only on spread inputs, although constant keys win too
  (found by Codex, fixed in `5b33725`); the GPU over std range of P09.7 left out sorted keys (467 times; 470 in the
  table came from rounded times); P12.2 gave P09.7 13 inputs instead of six
  ([note](docs/research/31-claim-review.md), [checks](docs/validation/p12-3-claim-review-checks.txt)).
  Not done: the other sentences of the research notes 14 to 30 were not reviewed one by one; a paraphrase of a
  replaced text is not detected.
  CI evidence: PR #87 at `f31c1d3` passed phase-order, source-layout and tests. Codex reviewed `b1c3408` and raised
  one P2 finding: the scaling claims said spread inputs only and the check did not compare with `std`; fixed in
  `5b33725`. Codex did not review the fix; merged as `cf6d171` at the user's request.

- [x] P12.4 Publish commands and raw manifests
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for publish commands and raw manifests.
  - [x] Implement or document the contract in docs/research.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Evidence: `docs/research/raw-manifest.json` lists the 22 raw result files of `docs/validation` (P07.6 to P11.5)
  with the command, program, note, commit, tree changes, SHA-256, size and lines of each, and
  `docs/research/32-reproduction.md` publishes the commands as a table generated from it. `experiments/raw_manifest.py
  --check` fails on an unlisted or missing file, a field that differs from the file or its header, a command that
  does not run the program with `--release --locked` or does not write the file, a note that does not link it, or a
  derived file without its source; it runs in CI through `experiments/test_raw_manifest.py` (33 tests, 33 of 33
  mutants killed). `--history` checks each commit and program in a full clone. At `8f1657e`: 0 problems for both.
  The review found that the programs of P07.6, P08.1 and P08.5 ran before they were committed (first commits
  `d592a04`, `c7e746c`, `0e6cd90`, with the same sort code as the header commits), and that the default-allocator
  control run of P11.2 was linked by no note ([note](docs/research/32-reproduction.md),
  [checks](docs/validation/p12-4-raw-manifest-checks.txt)).
  Not done: the programs did not record their own command lines, so a command is taken from its note; files with a
  changed tree cannot be rebuilt from a commit alone; rerunning gives new times, not the same bytes; the `.md` tables
  and `.txt` logs are not in the manifest.
  CI evidence: PR #88 at `3ffe7a8` passed phase-order, source-layout and tests (105 Python tests, 7 history tests
  skipped in the one-commit clone of CI); Codex reviewed it with no finding; merged as `90ad7b5` at the user's
  request.

## P13 - Remedies

Dependencies: P12; target crates/ralps-cpu, crates/ralps-core, crates/ralps-gpu and crates/ralps-bench.

- [x] P13.1 Detect presorted input
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for detect presorted input.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Remedy for: N4 of the negative results: on sorted keys at 10,000,000 keys, 12 workers are 13 times slower than `std`,
  which detects the order.
  Evidence: with `BlockSettings::detect_presorted`, `sort_block` checks the root before its bounds (`presorted_leaf`,
  on the pool with `key_order_chunks` in `ralps-cpu`): an ascending block is one `Sorted` leaf, or `Constant` when
  its ends are equal, and a descending block one `Reversed` leaf that is reversed, with the bits of
  `reference_sort`. At `49c1475`, clean tree, on 10,000,000 keys: sorted 480.5 to 16.5 ms sequential and 118.3 to
  4.93 ms with 12 workers (1.47 times faster than `std`), reverse 138.8 to 16.8 ms with 12 workers (1.19 times);
  the other inputs within the noise of the run. 9 tests in `presorted_input.rs`, 2 in `parallel_recursion.rs`, 15 of
  18 mutants killed, the 3 others equivalent ([note](docs/research/33-presorted-input.md),
  [checks](docs/validation/p13-1-presorted-checks.txt)).
  Not done: off by default in the benchmarks; only the root is checked, so a nearly sorted block is split as before;
  12 workers stay slower than `std` on sorted and reverse keys at 1,000,000 keys; one run for each setting.
  CI evidence: PR #92 at `6d19afd` passed phase-order, source-layout and tests; Codex could not review it (usage
  limit); merged as `2f193d8` without Codex at the user's request.

- [x] P13.2 Call the standard sort below a measured size
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for call the standard sort below a measured size.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Remedy for: N4 of the negative results: from 1,000 to 100,000 keys no sorter of the project beats `std` (0 of 234
  cells).
  Evidence: with `BlockSettings::standard_max_keys`, both `sort_block` first sort a block of more than one key and
  at most that many keys as one `Standard` leaf with `reference_sort`, before the presortedness check and outside
  the pool. `experiments/standard_threshold.py` takes the threshold from a scaling matrix without it (the largest
  size below the first size at which 12 workers beat `std` on one input): 100,000 keys, recorded as
  `ralps_cpu::MEASURED_STANDARD_MAX_KEYS` and checked in CI. At `e56253d`, clean tree, from 1,000 to 100,000 keys the
  median speedup over `std` of the sequential sort and of 12 workers goes from 0.11-0.70 to 0.98-1.00; above, no
  change beyond noise. 5 tests in `standard_threshold.rs`, 1 in `parallel_recursion.rs`, 10 Python tests, 9 of 9
  mutants killed ([note](docs/research/34-standard-threshold.md),
  [checks](docs/validation/p13-2-standard-checks.txt)).
  Not done: off by default; one threshold for every input and number of workers; a coarse grid between 100,000 and
  500,000 keys; one run for each setting on a busy machine; it gives a tie with `std`, not a gain.
  CI evidence: PR #93 at `f361ee9` passed phase-order, source-layout and tests; Codex could not review it (usage
  limit); merged as `d01dc67` without Codex at the user's request.

- [x] P13.3 Add sampled splitters as a candidate grid
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for add sampled splitters as a candidate grid.
  - [x] Implement or document the contract in crates/ralps-core.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Remedy for: N1 of the negative results: sampled splitters are fastest on 14 of 26 inputs, the union grid on 3.
  Evidence: with `BlockSettings::sampled_splitters`, every node also counts a grid of quantiles from a sample of
  16 keys per cell, with as many bins as the union grid has cells, and its partition competes under the same score;
  `max_cells` covers it. At `7e9dcf2`, clean tree, the matched ablation of P11.3 at 1,000,000 keys gives a negative
  result: the recursion of RALPS is 1.50 times slower in the median (0.74 to 1.82), faster only on multimodal keys,
  because the extra candidate costs one more full count of the node. The correctness matrix with the setting passes
  22,176 of 22,176 cells, GPU included. 6 tests in `sampled_splitters.rs`, 1 in `parallel_recursion.rs`, 6 of 7
  mutants killed, the survivor a sample size ([note](docs/research/35-sampled-splitters.md),
  [checks](docs/validation/p13-3-sampled-checks.txt)).
  Not done: off by default, so N1 is not remedied; replacing the union count by the sample grid, instead of adding
  it, is a change of the method and was not tested; the score does not price the count of a candidate; the
  parallel recursion was not timed with the setting; one run of each setting.
  CI evidence: PR #94 at `05b8064` passed phase-order, source-layout and tests; Codex could not review it (usage
  limit); merged as `49ad3b3` without Codex at the user's request.

- [x] P13.4 Split cells just above the GPU leaf capacity with a small grid
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for split cells just above the GPU leaf capacity with a small
  grid.
  - [x] Implement or document the contract in crates/ralps-gpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Remedy for: N5 of the negative results: from 1,048,576 keys a second level of the recursion multiplies the GPU
  submissions by about 80.
  Evidence: with `DeviceSortOptions::global_leaf_keys`, `device_sort_with` sorts a node above the leaf capacity and
  of at most that many keys in global memory with a bitonic network, in the submission of the other leaves, instead
  of splitting it; off by default. At `e3b6f67`, clean tree, on the Intel UHD with 16,384 keys: at 1,048,576 keys
  316 submissions become 4 and the GPU time goes from 1,045.6 to 259.7 ms; at 2,097,152 keys 751 become 4, 2,638.2
  to 593.4 ms; the GPU stays 10 to 13 times slower than `std`. 3 CPU tests of the network (every 0-1 sequence up to
  14 keys), 4 GPU tests, the other GPU tests passing, 10 of 12 mutants killed
  ([note](docs/research/36-gpu-global-leaves.md), [checks](docs/validation/p13-4-gpu-checks.txt)).
  Not done: off by default; one GPU, one input and one run per setting; 16,384 was not tuned; the network does not
  use shared memory for its early steps; the GPU still loses at every size.
  CI evidence: PR #95 at `ae26c62` passed phase-order, source-layout and tests; Codex reviewed it with no finding;
  merged as `4509ec6` at the user's request.

- [x] P13.5 Measure the remedies again
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for the measurements of the remedies.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Reason: the remedies of P13.1 to P13.4 are measured only by their own task.
  Evidence: `--remedies` of `scaling_matrix`, `ablation_matrix`, `raw_timings` and `gpu_crossover` turns on the
  presortedness check and the standard sort up to 100,000 keys, and the global leaves of 16,384 keys on the GPU; the
  sampled splitters are left out. At `b580132`, clean tree, each run without and with the flag: at 100,000 keys the
  154 slower cells of the raw timings become 155 undecided and 1 faster (two runs of `std`); with 12 workers at
  10,000,000 keys sorted keys go from 0.06 to 1.43 times `std`, reverse from 0.15 to 1.16, and 8 of 13 inputs win
  instead of 6; repeated keys, one thread and the GPU still lose. 2 bench tests, 10 tests of
  `experiments/remedies.py`, 10 of 10 mutants killed ([note](docs/research/37-remedies.md),
  [checks](docs/validation/p13-5-remedies-checks.txt)). Two noisy runs and five disturbed attempts were discarded.
  Not done: one run of each setting; no intervals beyond 1,000,000 keys; the baseline is still the sequential `std`.
  CI evidence: PR #96 at `9132daf` passed phase-order, source-layout and tests; Codex hit its usage limit and did not
  review it; merged as `eca35a5` at the user's request.

- [x] P13.6 Compare with a parallel standard sort
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for the parallel standard sort baseline.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Reason: every win of RALPS is measured against the sequential `std` sort; `par_sort_unstable` of Rayon on the same
  12 workers was never measured.
  Evidence: `Sorter::Rayon` runs `par_sort_unstable_by(SortKey::total_order)` on its own pool; `--rayon` of
  `raw_timings` and `scaling_matrix` adds it for each pool size, and `uncertainty` gives each `parallel-N` cell its
  speedup over `rayon-N` with interval and verdict. At `ad0d223`, clean tree, with `--remedies`: with 12 workers at
  1,000,000 keys RALPS is slower than Rayon on 20 of 26 inputs (0.19 to 0.52) and faster only on constant, sorted
  and reverse keys (1.24 to 1.80); on uniform keys at 10,000,000 keys it reaches 0.76; Rayon with 1 worker is 1.3 to
  11 times faster than the sequential recursion. 3 baseline tests, 1 uncertainty test, 7 of 7 mutants killed
  ([note](docs/research/38-parallel-baseline.md), [checks](docs/validation/p13-6-rayon-checks.txt)). One disturbed
  attempt was discarded.
  Not done: at 10,000,000 keys only uniform keys ran, the memory guard refused the other inputs; one run; other
  parallel sorts were not measured.
  CI evidence: PR #97 at `196b9c1` passed phase-order, source-layout and tests; Codex reviewed it with no finding;
  merged as `8cb87b7` at the user's request.

## P14 - Samplesort

Dependencies: P13; target crates/ralps-cpu and crates/ralps-bench.

- [x] P14.1 Add a parallel samplesort
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for the parallel samplesort.
  - [x] Implement or document the contract in crates/ralps-cpu.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Reason: a prototype outside the repository sorted spread inputs 1.1 to 1.5 times faster than `par_sort_unstable`
  of Rayon, where the union grid loses to sampled splitters.
  Evidence: `samplesort` of `ralps-cpu` splits a block by 255 sampled splitters in an implicit tree, classifies each
  key once into one byte, scatters each chunk into exclusive slices of one scratch array and sorts each bucket by
  `reference_sort` or splits it again; the standard threshold, the presortedness check, the depth bound and the
  budget decide before a split. Its output equals `reference_sort` bit for bit on 10 distributions with 1 to 7
  workers, on hard `f64`, `i64` and `f32` keys and on small blocks; 5 integration and 2 unit tests, 11 of 11 mutants
  killed ([note](docs/research/39-samplesort.md), [checks](docs/validation/p14-1-samplesort-checks.txt)).
  Not done: no timing (P14.3); the regular sample can miss a periodic input; no equality buckets; the bucket bytes
  are not in the budget.
  CI evidence: PR #99 at `7a89253` passed phase-order (rerun once #98 had closed P13), source-layout and tests;
  Codex reviewed it with no finding; merged as `634ba9f` at the user's request.

- [x] P14.2 Check the samplesort on the correctness matrix
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for the samplesort on every cell of the correctness matrix.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Reason: the prototype was checked only against `sort_unstable` on 7 distributions.
  Evidence: `correctness_matrix --samplesort` adds `samplesort-N` on each pool of both configurations. At `90b63ee`,
  clean sort code, with the GPU: all 38,016 cells pass both oracles, the 15,840 samplesort cells included (3,960 of
  them at 100,000 and 1,000,000 keys, where a split can run). 2 tests (every type, distribution and order at 66,313
  keys without and with the remedies; the program rows), 5 of 5 mutants killed
  ([note](docs/research/40-samplesort-correctness.md), [checks](docs/validation/p14-2-samplesort-checks.txt)).
  Not done: the matrix does not record the splits; no size above 1,000,000 keys; the remedies are not on in the
  matrix cells.
  CI evidence: PR #100 at `4f0c10f` passed phase-order, source-layout and tests; Codex reviewed it with no finding;
  merged as `fecddba` at the user's request.

- [x] P14.3 Measure the samplesort against the standard sorts
  - [x] Review prerequisite evidence and current implementation.
  - [x] Specify input/output contract and failure behavior for the comparison with `std` and Rayon.
  - [x] Implement or document the contract in crates/ralps-bench.
  - [x] Add targeted nominal and adversarial verification.
  - [x] Execute applicable checks and attach raw evidence.
  - [x] Review diff, update documentation and record blockers.
  Reason: the prototype was measured once, on a loaded machine, without intervals.
  Evidence: `raw_timings` and `scaling_matrix` with `--samplesort` add `samplesort-N` after Rayon, and `uncertainty`
  gives each its speedup over `rayon-N`; `--max-other-load 20` measures an input again, up to 10 times, when other
  programs used more than 20 % of the machine. At `4b5119b`, clean sort code, remedies on: with 12 workers the
  samplesort ties with Rayon at 10,000,000 keys (median 1.01 for u64, 0.98 for f64, mostly "undecided"), is slower at
  1,000,000 keys (0.84, 0.88), and reaches 0.33 to 0.38 of Rayon on duplicate keys; it wins only on constant, sorted
  and reverse keys. Across the 77 cells, `samplesort-12` is faster than `rayon-12` on 19, slower on 31, undecided on
  27 (`parallel-12`: 15, 56, 6). It is 1.5 to 2.2 times faster than the parallel recursion. 102 attempts were
  discarded and redone for load, and 6 inputs stayed above 20 % and have no timing; 282 earlier series were
  discarded. 7 tests added, 10 of 10 mutants killed ([note](docs/research/41-samplesort-timing.md),
  [checks](docs/validation/p14-3-samplesort-timing-checks.txt)).
  Not done: the prototype's gain of 1.1 to 1.5 times is not reproduced; at 100,000 keys the remedies send every
  block to `std`, with the threshold of the union grid; no equality buckets; the retry path was checked by hand only.
  CI evidence: PR #101 at `e939b79` passed phase-order, source-layout and tests; Codex reviewed `724b8ce` and found
  that a failed measurement could be discarded as a noisy attempt (P2), fixed by `2b0ca90`; the fix was not reviewed
  again by Codex; merged as `95be9b5` at the user's request.

## P15 - Equality buckets

Dependencies: P14; target crates/ralps-cpu and crates/ralps-bench.

- [ ] P15.1 Add equality buckets to the samplesort
  - [ ] Review prerequisite evidence and current implementation.
  - [ ] Specify input/output contract and failure behavior for the equality buckets of the samplesort.
  - [ ] Implement or document the contract in crates/ralps-cpu.
  - [ ] Add targeted nominal and adversarial verification.
  - [ ] Execute applicable checks and attach raw evidence.
  - [ ] Review diff, update documentation and record blockers.
  Reason: on duplicate keys at 10,000,000 keys the samplesort reaches only 0.33 to 0.38 of Rayon, because it keeps
  splitting and sorting blocks of equal keys (P14.3).
  Evidence: a splitter that occurs twice or more among the 255 of a split gets an equality bucket right after the
  bucket below it, neither sorted nor split again; the tree holds the distinct splitters, padded with the largest,
  and one comparison more per key chooses between two tables of output buckets, at most 256. `SampleStats` counts
  the equality buckets. At `ad26a52`, clean sort code, with the GPU: all 38,016 cells of the correctness matrix pass,
  the 15,840 samplesort cells included. 4 unit and 1 integration tests added (order of the output buckets, 256
  buckets, frequent `u64` and `f64` keys with NaN payloads and both zeros), 8 of 8 mutants killed
  ([note](docs/research/42-equality-buckets.md), [checks](docs/validation/p15-1-equality-checks.txt)).
  Not done: no timing (P15.3); the matrix does not record the equality buckets; the extra comparison runs on every
  key.

- [ ] P15.2 Measure a standard threshold for the samplesort
  - [ ] Review prerequisite evidence and current implementation.
  - [ ] Specify input/output contract and failure behavior for the threshold of the samplesort.
  - [ ] Implement or document the contract in crates/ralps-cpu and crates/ralps-bench.
  - [ ] Add targeted nominal and adversarial verification.
  - [ ] Execute applicable checks and attach raw evidence.
  - [ ] Review diff, update documentation and record blockers.
  Reason: the remedies send every block of at most 100,000 keys to `std`, a size measured for the union grid, so
  the samplesort never splits there and is 0.29 to 0.56 of Rayon (P14.3).

- [ ] P15.3 Measure the samplesort again against the standard sorts
  - [ ] Review prerequisite evidence and current implementation.
  - [ ] Specify input/output contract and failure behavior for the comparison with P14.3, `std` and Rayon.
  - [ ] Implement or document the contract in crates/ralps-bench.
  - [ ] Add targeted nominal and adversarial verification.
  - [ ] Execute applicable checks and attach raw evidence.
  - [ ] Review diff, update documentation and record blockers.
  Reason: a gain on repeated keys must be measured with intervals against P14.3, and must not cost the spread keys.
