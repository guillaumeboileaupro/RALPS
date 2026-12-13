---
name: security-hardening
description: RALPS security-hardening procedure and evidence gates.
---

# security-hardening

1. Treat input lengths, keys, configs and benchmark files as untrusted.
2. Check integer overflow, memory budgets and recursion limits.
3. Audit unsafe scatter and FFI ownership, lifetimes and device errors.
4. Prevent secret commits and untrusted CI execution.

## Exit criterion
All applicable checks have explicit evidence in the PR; failures and unavailable checks are reported.
