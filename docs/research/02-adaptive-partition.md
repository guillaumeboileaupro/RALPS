# Recursive adaptive partition

At each node reduce local bounds, construct both grids, count exact union, evaluate linear, geometric, union, empirical quantile and radix candidates. Score estimated critical path plus profiling, scatter and memory costs. Refine overloaded bins when n_i>(1+epsilon)C and predicted benefit is positive. Constant blocks, small blocks, depth exhaustion, no progress and excessive cost trigger fallback. Use local statistics rather than global distribution assumptions.

Example: one million keys, eight workers, populations 50k,80k,70k,480k,170k,60k,50k,40k. Split 480k into 110k,250k,80k,40k; split 250k into 80k,90k,80k; refine 170k separately. Illustrative only.

Pseudocode: reduce -> profile -> score -> exclusive scan -> scatter -> recursively process ordered children -> reconcile buffer ownership. Quantile candidates require independent exact counts before scatter. Do not infer exact counts from samples.
