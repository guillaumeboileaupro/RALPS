---
name: numeric-correctness
description: RALPS numeric-correctness procedure and evidence gates.
---

# numeric-correctness

1. Use total_cmp for floats and preserve original bits.
2. Test signed zeros, NaNs, subnormals, extrema and duplicate boundaries.
3. Compare exact histograms and multiset against independent oracles.
4. Reject a partition that fails exhaustive membership.

## Exit criterion
All applicable checks have explicit evidence in the PR; failures and unavailable checks are reported.
