# Normative specification
| ID | Requirement | Verification |
|---|---|---|
| R01 | Sort six numeric types using declared total order | Differential oracle |
| R02 | Preserve all bit patterns and multiplicities | Multiset equality |
| R03 | Reduce local bounds before profiling | Instrumentation |
| R04 | Count exact union of simultaneous grids | Histogram oracle |
| R05 | Deduplicate boundaries and cover all keys | Boundary properties |
| R06 | Scatter into disjoint ordered ranges | Offset oracle |
| R07 | Refine overloaded ranges adaptively | Skew tests |
| R08 | Bound recursion and detect no progress | Adversarial tests |
| R09 | Sort leaves without comparative merge | Differential oracle |
| R10 | Parallel CPU execution | Safety review and stress |
| R11 | Equivalent GPU ordering | Device tests |
| R12 | Hardware-aware routing | Transfer-inclusive ablation |
| R13 | Reproducible benchmarks | Raw manifest |
| R14 | Bounded scratch allocation | Memory stress |
## Ordering
Unsigned and signed integers use natural order. Floats use Rust total_cmp, preserving NaN payloads and signed zeros. Separate negative, zero and positive finite regions; reverse magnitude order for negatives. Nonfinite values use total-order fallback. Stability for associated payloads is outside initial scope.
## Algorithm
```text
sort(block, depth):
  if singleton or constant in total order: return
  if small or depth >= limit: fallback_sort(block); return
  bounds = reduce(block)
  grids = linear_and_geometric(bounds)
  counts = exact_union_histogram(block, grids)
  candidate = minimize_predicted_cost(counts, alternatives)
  if no_progress or benefit <= cost: fallback_sort(block); return
  offsets = exclusive_scan(candidate.counts)
  scatter_into_disjoint_ranges(block, offsets)
  parallel_for ordered child: sort(child, depth+1)
  reconcile scratch ownership
```
Intervals are half-open except the last includes the maximum. Deduplicate rounded boundaries. Use widened integer arithmetic and overflow-safe floating calculations. Every key belongs to exactly one interval; counts sum to n. Prefix offsets cover [0,n) without overlap. Induction on depth proves permutation and sortedness: each leaf is sorted and adjacent ordered intervals cannot invert. Depth limit guarantees termination. With binary boundary search, depth D and B bins, profiling work is O(n D log B), scatter O(n D), plus metadata and leaf sorting. No unconditional linear complexity claim.
