---
name: ci-quality-gates
description: RALPS ci-quality-gates procedure and evidence gates.
---

# ci-quality-gates

1. Run formatting, clippy, Rust tests and analytical Python tests locally.
2. Record exact exit codes and toolchain versions.
3. Separate CPU checks, software GPU adapter checks (llvmpipe) and actual GPU device checks.
4. Pin third-party CI actions to verified commit SHAs.
5. Do not mark unavailable GPU tests as passed.

## Exit criterion
All applicable checks have explicit evidence in the PR; failures and unavailable checks are reported.
