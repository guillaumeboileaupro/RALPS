---
name: architecture-review
description: RALPS architecture-review procedure and evidence gates.
---

# architecture-review

1. Read METHOD.md, ARCHITECTURE.md and ALGORITHM.md.
2. Trace ordering, ownership, offsets and fallback across component boundaries.
3. Check that core has no device dependency and GPU remains optional.
4. Review allocation and arithmetic failure paths.
5. Require an updated diagram and interface tests for contract changes.

## Exit criterion
All applicable checks have explicit evidence in the PR; failures and unavailable checks are reported.
