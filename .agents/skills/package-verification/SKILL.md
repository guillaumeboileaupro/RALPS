---
name: package-verification
description: RALPS package-verification procedure and evidence gates.
---

# package-verification

1. Verify crate identity, version, license and maintenance on official sources.
2. Inspect Cargo.lock, features, transitive dependencies and advisories.
3. Check actual API against selected version.
4. Reject unnecessary dependencies and unverified CUDA bindings.

## Exit criterion
All applicable checks have explicit evidence in the PR; failures and unavailable checks are reported.
