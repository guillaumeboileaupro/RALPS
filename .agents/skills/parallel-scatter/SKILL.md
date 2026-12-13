---
name: parallel-scatter
description: RALPS parallel-scatter procedure and evidence gates.
---

# parallel-scatter

1. Derive per-worker exclusive offsets from exact counts.
2. Prove disjoint ranges and checked capacity before writes.
3. Test uneven chunks, empty bins and hot bins.
4. Keep scalar reference and compare every optimized path.

## Exit criterion
All applicable checks have explicit evidence in the PR; failures and unavailable checks are reported.
