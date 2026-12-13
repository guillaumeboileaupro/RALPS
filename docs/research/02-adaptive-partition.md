# Recursive hybrid partition
Each block independently computes local min/max, population, linear and logarithmic profiles, quantiles, dispersion, entropy and duplicate indicators where economical. Both grids coexist; choose or combine boundaries locally. For signed data use ordered negative/zero/positive regions; for floating keys define total order including NaNs, signed zero, infinities and subnormals. Use overflow-safe integer arithmetic and avoid per-key logarithms where possible (CLZ/LZCNT, exponent fields, binary boundary search).
Target C=n/p or n/(kp) for overdecomposition. Refine if population/C > 1+epsilon. Example n=1e6,p=8: populations 50k,80k,70k,480k,170k,60k,50k,40k; refine 480k into 110k,250k,80k,40k; refine 250k into 80k,90k,80k. Also refine 170k. These are illustrative counts, not measured data.
Use CV=std(counts)/mean(counts) as diagnostic, alongside maximum load and predicted local sort cost. Compare candidates with normalized J=alpha*CV+beta*read_cost+gamma*movement_cost; calibrate weights, do not assume equal bins imply equal work. Allow linear, geometric, hybrid, quantile and radix fallback. Stop on constant block, small block, depth limit, no progress, or predicted cost exceeding benefit. Constant blocks may be copied in parallel without sorting. Keep exact counts and reuse them when valid.
Pseudocode:
```
partition(block):
  if constant or small or budget exhausted: return leaf
  profile = count_union(block, local_bounds)
  boundaries = choose(profile, cost_model)
  if no_progress: return fallback_leaf
  children = scatter_by_prefix_sums(block, boundaries)
  return ordered_parallel_map(partition, children)
```
Proof obligations: disjoint ordered intervals, complete coverage, exact permutation, non-overlapping scatter writes, termination and sorted leaves. Concatenation in interval order needs no comparative merge. Stable ordering is optional and must be specified separately.
