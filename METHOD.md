# RALPS: scientific and algorithmic specification

## 1. Research question

Can simultaneous linear and logarithmic distribution analysis, followed by local recursive refinement, reduce the critical path of parallel numeric sorting enough to offset its additional memory traffic?

RALPS is not a claim of universally linear sorting. It is an adaptive distribution sort whose distinguishing research hypothesis is the joint use of two coordinate systems to choose ordered partitions at multiple scales.

## 2. Input and output contract

RALPS accepts finite-length arrays of `u32`, `u64`, `i32`, `i64`, `f32`, or `f64`.
Empty arrays and singletons are valid. Every bit pattern of a supported type is a valid key.

**R01.** Integer keys use ascending numeric order, with signed integers compared as signed values.
Floating-point keys use the corresponding Rust `total_cmp`. In ascending order, the groups are
negative quiet NaNs, negative signaling NaNs, negative infinity, negative finite values, negative
zero, positive zero, positive finite values, positive infinity, positive signaling NaNs, and
positive quiet NaNs. Within a NaN group, payload order is descending for negative NaNs and ascending
for positive NaNs. Use this same order for bounds, interval membership, and leaf sorting.

**R02.** A successful result has the same length and the same count of each original bit pattern as
the input. For floats, count by `to_bits()` so that the two zeros and distinct NaN encodings remain
separate. Coordinate calculations may produce approximate boundaries. Scatter and leaf sorting move
original keys without replacing them with calculated values. Stability is outside the initial
key-only contract.

An unsupported key type lies outside this contract. Backend failures follow the architecture error
model and must never publish a partial array as a successful result.

## 3. Global profiling

First reduce the minimum and maximum. A separate reduction is necessary unless bounds are already known. For a positive nonconstant domain [a,b], define B intervals in each coordinate system.

Linear boundary L_i = a + (b-a)i/B.

Geometric boundary G_i = exp(log(a) + i(log(b)-log(a))/B).

Set endpoints explicitly to a and b. Deduplicate rounded boundaries. For integer keys compute linear boundaries with widened arithmetic. Geometric candidates may be approximate but membership must use the actual stored boundaries.

The linear coordinate measures absolute distances; the logarithmic coordinate measures relative distances. A single distribution may exhibit structure in both.

## 4. Simultaneous histogram

Let U be the sorted unique union of L and G. At most 2B-1 intervals remain. Each interval is half-open except the last, which includes b. Each key increments exactly one union counter. In the same pass both marginal histograms can be obtained by mapping union cells to their parent bins, or by reducing the union counters afterward.

Placement on the combined grid requires exact counts for U. Counting U directly needs one membership
search per key. Exact marginals over the same keys also determine these counts (Lemma 2c), so direct
counting is an implementation choice. Sampled or approximate marginals cannot reserve scatter offsets.

**Membership contract (R04, R05).** The contract applies to one region with bounds a < b in the R01
order.

- Candidates are keys of the input type. Discard every candidate c that does not satisfy a < c < b.
  This removes NaN and candidates rounded onto or past an endpoint.
- Insert a and b, sort with the R01 order, and remove keys that are equal in that order. The stored
  result is a = u_0 < u_1 < ... < u_m = b, with m >= 1. For floats, use `total_cmp` rather than `==`.
- Cell j is [u_j, u_{j+1}) for j < m-1. The last cell is [u_{m-1}, b].
- The cell of x is min(r(x)-1, m-1), where r(x) is the number of stored boundaries <= x.
- Interval direction follows key order. For negative keys, a boundary therefore belongs to the cell
  whose magnitudes are less than or equal to its own. Compute integer magnitudes in the unsigned
  type because the magnitude of the signed minimum does not fit in the signed type.

A constant region stops before grid construction. A key outside [a,b], an unsorted or repeated
boundary, or a counter overflow is an internal error. Report it before scatter and never clamp the
key into a cell.

For signed domains, use separate negative and positive magnitude grids and a zero region. Reverse the negative magnitude order. Handle floating nonfinite values separately according to total order. Never apply log directly to a nonpositive value.

## 5. Partition choice

Let h_j be union cell populations. A candidate partition is a sequence of contiguous groups of union cells. It may preserve the linear grid, geometric grid, entire union or coalesce adjacent cells to approach a target population. Exact counts for these candidates follow from prefix sums of h.

Quantile or radix fallback can introduce new boundaries, but requires another exact counting pass. A sample is not sufficient to reserve scatter offsets.

For p workers and overdecomposition factor k, target C=n/(kp). The factor k is a tunable parameter, not a proven optimum. Measure max population, coefficient of variation and predicted leaf cost. Empty cells may be skipped. Coalescing must preserve numeric ordering.

Choose the candidate minimizing estimated profiling, movement, scheduling and critical-path leaf costs. The precise scoring coefficients require calibration. A split is rejected when it does not reduce the largest nonempty child or predicted savings fail to exceed incremental cost.

## 6. Ordered scatter

Compute exclusive prefix offsets O_j=sum_{i<j} h_i. For worker t with local counts h_tj, reserve start(t,j)=O_j+sum_{s<t}h_sj. Each worker writes only its reserved interval. No atomic increment is needed in the scatter hot path when counts and worker chunks are fixed.

**Scatter contract (R06).** Bin j is a cell or a group of consecutive cells from Section 4. The
input has n keys, split into one fixed chunk per worker. Chunks are disjoint and cover the input.

- The count pass and the scatter pass use the same chunks, the same stored boundaries and the same
  bin function. The input does not change between or during the passes.
- The output buffer holds at least n keys and does not overlap the input. The offset type can
  represent n.
- Before any write, use checked arithmetic to verify that the counts of worker t sum to its chunk
  length and that all chunk lengths sum to n.
- Each worker keeps a private cursor for each bin. The cursor begins at start(t,j) and advances by one
  after each write. The reserved range is R(t,j) = [start(t,j), start(t,j)+h_tj).
- A write requires cursor < start(t,j)+h_tj. An implementation may omit this check only after it
  establishes the first condition by other means.

Row sums do not detect a key counted in one bin and scattered to another. The cursor check does. Any
violation is an internal error. The output is then incomplete and must not be published, and the
input remains intact.

The scatter creates ordered but internally unsorted blocks. Adjacent blocks cannot contain inverted keys because their intervals are disjoint and ordered.

## 7. Recursive adaptation

For every overloaded child, repeat bounds reduction, simultaneous profiling, candidate selection and scatter using that child's own bounds. The global distribution is not assumed to describe local density.

Terminate on constant total-order keys, singleton, small leaf, maximum depth, no progress, memory budget or unfavorable predicted cost. Sort remaining leaves using a reference comparison sort initially; evaluate local radix later.

**Recursion contract (R08).** The root has depth 0 and each child has the depth of its parent plus one.

- `max_depth` is finite. A node at `max_depth` is a leaf.
- Each node reduces its own bounds. They are the smallest and largest keys present, not inherited
  interval boundaries.
- A partition makes progress only if it has at least two nonempty bins. This is equivalent to every
  child being smaller than its parent.
- Accept a split only if it makes progress and `savings > cost` is true. A NaN estimate makes this
  comparison false, so the node becomes a leaf.
- Recurse only into nonempty bins. A child never waits for its parent or a sibling.
- The leaf sort terminates, needs no scratch allocation and works for every key count. It is
  therefore available when the memory budget is exhausted.

Every rejected split leads to the leaf sort. None of these conditions is an error.

Independent leaves are scheduled through work stealing. Large children can themselves use parallel profiling and scatter. Avoid nested oversubscription. A worker need not own a fixed numeric interval for the entire execution.

## 8. Output and buffer ownership

After all leaves are sorted, their concatenation is sorted without a comparative merge. This does not imply zero copying: ping-pong buffers can leave different leaves in different buffers. The implementation must reconcile ownership into one output array and include this traffic in measurements.

## 9. Pseudocode

```text
ralps(A, config):
    validate_config(config)
    allocate_checked_scratch(A.length)
    process(A, scratch, depth=0)
    reconcile_output()
process(A, scratch, depth):
    if length <= 1: return
    if small or depth_limit: reference_sort(A); return
    bounds = parallel_reduce(A)
    if constant_in_total_order(bounds): return
    L,G = construct_grids(bounds)
    U = sorted_unique_union(L,G)
    H = exact_parallel_histogram(A,U)
    candidates = contiguous_partitions(U,H)
    P = select_minimum_predicted_cost(candidates)
    if no_progress(P) or not_profitable(P):
        reference_sort(A); return
    offsets = exclusive_scan(P.counts)
    parallel_scatter(A,scratch,P,offsets)
    parallel_for child in ordered_ranges(offsets):
        process(child, alternate_buffer, depth+1)
    reconcile_children()
```

## 10. Correctness

Lemma 1 (exact union membership): under the Section 4 contract, each key x in [a,b] belongs to exactly
one cell, and the cell formula returns it. There are at most 2B-1 cells.

Proof. Since u_0 = a <= x, r(x) >= 1. Let i = r(x)-1. The boundaries are strictly increasing, so
those <= x are exactly u_0,...,u_i.

- If i < m-1, then u_i <= x < u_{i+1}, so x is in cell i. For j < i, x >= u_i >= u_{j+1} excludes
  cell j. For j > i, x < u_{i+1} <= u_j excludes cell j.
- If i = m-1, then u_{m-1} <= x < b, so x is in the last cell. If i = m, then x = b, which is also in
  the last cell, and the formula returns m-1. In both cases x >= u_{m-1} >= u_{j+1} excludes every
  cell j < m-1.

Each grid contributes at most B-1 interior boundaries. With the two endpoints, U has at most 2B
boundaries and 2B-1 cells. Deduplication only removes a repeated value, so the set of boundaries and
the covered domain do not change. The proof uses the stored boundaries and the total order only. Any
rounding error in a candidate can change balance but cannot change correctness. QED.

Lemma 2 (exact counts): let h_j be the number of keys assigned to cell j.

(a) The h_j sum to the region length, because Lemma 1 assigns each key to one cell.

(b) Let the linear grid, after the same clipping and deduplication, be a subset of U. Each linear cell
is then a union of consecutive cells of U, and its count is the sum of their counts. The same holds
for the geometric grid. Both marginals therefore follow from h without another key scan.

(c) Conversely, let F(u) be the number of keys < u for u < b, and let F(b) be the region length.
Prefix sums of an exact marginal give F at every boundary of its grid. Each boundary of U belongs to
at least one of the two grids, so F is known on U and h_j = F(u_{j+1})-F(u_j). Both marginals must
count the same keys against the same stored boundaries.

Region composition: the ordered regions are negative NaN, negative infinity, negative finite, zero,
positive finite, positive infinity and positive NaN. Integer types use only the negative, zero and
positive regions. These regions are disjoint and cover every key under R01. Applying Lemma 1 inside
each nonempty, nonconstant region and using one cell for any other nonempty region assigns each key
to exactly one global cell. Ordering cells by region and then by index preserves key order. The region
length counts then sum to n.

`tests/union_membership_contract.rs` checks the contract against interval predicates that do not use
the cell formula. The test includes its own small reference functions. It does not verify the
production histogram, which is planned in P04.

Lemma 3 (scatter disjointness): under the Section 6 contract:

(a) The ranges R(t,j) are pairwise disjoint and their union is [0,n).

(b) A scatter that finishes without a cursor error writes each position of [0,n) exactly once and
preserves the multiset.

(c) No two workers write the same position, and no worker writes a position that another reads.

Proof of (a). Order the pairs (j,t) by bin, then by worker. By definition, start(t,j) is the sum of the
counts of all pairs before (j,t). The end of each range is therefore the start of the next one. The
first range starts at 0 and the last ends at n. If pair P comes before pair Q, the end of P is at most
the start of Q, so the ranges are disjoint. For y in [0,n), take the last pair whose start is <= y. Its
end is > y: for the last pair the end is n, and otherwise the end is the start of the next pair, which
is > y by choice. Thus y is covered. Empty ranges do not affect the argument.

Proof of (b). Worker t writes one key for each key in its chunk, which is sum_j h_tj writes. The cursor
check allows at most h_tj writes in bin j. The total can be reached only if every bin receives exactly
h_tj writes, so each cursor fills its range from start to end. By (a), each output position is written
once. Every input key is in one chunk and is copied once without changing its bits, so the output
contains the same multiset as the input.

Proof of (c). Each worker writes only inside its own ranges, which are disjoint from the others by (a).
Workers read only the input, which does not overlap the output, and their own cursors. No atomic
operation is needed for these writes. QED.

Disjoint positions do not prevent false sharing at range boundaries. This affects speed only and
remains to be measured.

Lemma 4 (block order): for any earlier nonempty bin i and later bin j, every key in i is < every key in
j under the declared order.

Proof. Bin i ends at a stored boundary u that is at most the lower boundary of bin j. Bin i is not the
last bin, so its upper bound is exclusive. Hence x < u <= y for x in bin i and y in bin j. Across two
regions, the region order gives the same result. By Lemma 3, bin i occupies the positions
[O_i, O_i+h_i), all before those of bin j. QED.

`tests/scatter_disjointness_contract.rs` checks Lemma 3 with small reference functions and an
independent owner map. It does not run threads or verify the production scatter, which is planned in
P05.

Lemma 5 (recursive termination): under the Section 7 contract, an input of n >= 1 keys produces a
finite recursion tree.

(a) The depth is at most min(max_depth, n-1).

(b) There are at most n leaves, n-1 splits and 2n-1 nodes.

Proof. An accepted split has at least two nonempty bins, whose sizes sum to the size of the node. Each
child therefore has at least one key fewer than its parent. A node at depth d has at most n-d keys, and
it has at least one, so d <= n-1. The depth limit gives the other bound. The leaves hold disjoint
nonempty sets of keys, so there are at most n of them. In a tree where every internal node has at least
two children, internal nodes are fewer than leaves, which gives n-1 splits and 2n-1 nodes. Each node
performs finite scans over its keys and at most 2B-1 cells per region, or one terminating leaf sort.
Children do not wait for each other, so any scheduler that eventually runs every ready task finishes.
QED.

The depth limit is not needed for termination, but it is needed to control cost. Coalescing can
isolate one key per split, which reaches depth n-1 and about n^2/2 key visits.

Lemma 6 (when progress fails): a partition of a nonconstant node makes no progress exactly when it
has a single bin. This happens if the node lies in one region whose U has no interior boundary, or if
coalescing merges every cell.

Proof. The node bounds are keys of the node. The smallest key is in the first bin and the largest is
in the last. With two or more bins, these are distinct nonempty bins. With one bin, the only child is
the node itself. QED.

Lemma 7 (integer depth without coalescing): for w-bit integer keys and B >= 2, let
L_i = a + floor((b-a)i/B). If every bin lies inside one linear cell, the depth is at most the smallest
d such that B^d >= 2^w, which is ceil(w/log2(B)). The grid is built for each region, on magnitudes for
negative keys.

Proof. In each region, let D = b-a < 2^w. Every child lies in one region. Two keys in the same
linear cell differ by at most ceil(D/B). Local bounds then give D' <= ceil(D/B) for each child, and
nested ceilings give at most ceil(D/B^d) at depth d. When B^d >= 2^w, this is at most 1. A node with
D = 0 is constant. A node with D = 1 has no interior candidate, so it is a leaf by Lemma 6. QED.

Lemma 7 does not apply to coalesced partitions, to the geometric grid alone or to floating-point keys.

Theorem (correctness): RALPS terminates and returns the input multiset in R01 order.

Proof. Lemma 5 gives termination. Use induction on the height of the recursion tree. A singleton or a
constant node is already sorted, and any other leaf uses a correct sort. At a split, Lemma 3 preserves
the multiset, the children are sorted by induction, and Lemma 4 shows that their concatenation is
sorted. Reconciliation copies each child to its own range. QED.

`tests/recursion_termination_contract.rs` checks Lemmas 5 to 7 with a sequential reference recursion.
It does not verify a scheduler or the production recursion.

## 11. Complexity and physical limits

With depth D and at most B' union cells per node, binary-search membership costs O(n D log B') across levels. Scatter costs O(nD). Leaf comparison work is sum m_i log m_i. Metadata and allocation costs are additional. Fixed-width radix leaf sorting changes the leaf term but does not remove profiling traffic.

For a level with n keys of w bytes, scatter reads and writes at least 2nw bytes. Bounds and histogram scans add reads. Bandwidth saturation limits scaling even with perfect balance. A lower bound on scheduling time is max(total_work/p, largest_indivisible_task).

## 12. CPU and GPU

CPU: Rust, Rayon, private histograms, deterministic reduction, checked offsets, SIMD only after scalar equivalence. Measure cache and NUMA effects.

GPU: CUDA, block-private histograms, scans, coalesced scatter, device-resident recursion or host metadata scheduling. Compare both approaches. Hybrid routing includes launch, synchronization, PCIe, residency and scratch capacity. Never assume GPU is faster solely from nominal bandwidth.

## 13. Research acceptance

Correctness must pass before speed comparisons. Compare linear-only, log-only, union without recursion, recursive union, quantile and radix alternatives on identical input. Compare against parallel radix, sample sort, IPS4o and CUB. Report absolute times, speedup, load imbalance, depth, bytes moved, and negative results. No measured superiority or novelty is asserted.

## 14. Visual explanation of the algorithm

## From conventional merge to ordered placement

```mermaid
flowchart LR
 A[Input] --> B[Independent chunks]
 B --> C[Local sorting]
 C --> D[Comparative merge]
 D --> E[Sorted output]
 A --> F[Ordered numeric partition]
 F --> G[Independent leaf sorting]
 G --> H[Concatenation without comparative merge]
```

## Two simultaneous coordinates

```mermaid
flowchart TD
 A[Local bounds] --> B[Linear grid]
 A --> C[Logarithmic grid]
 B --> D[Sorted union of boundaries]
 C --> D
 D --> E[Exact union histogram]
 E --> F[Linear marginal]
 E --> G[Log marginal]
 E --> H[Combined partition candidates]
 F --> I[Cost and balance evaluation]
 G --> I
 H --> I
```

## Recursive overload example

```mermaid
flowchart TD
 A[1000k keys] --> B[480k overloaded]
 A --> C[170k overloaded]
 A --> D[350k other bins]
 B --> E[110k]
 B --> F[250k overloaded]
 B --> G[80k]
 B --> H[40k]
 F --> I[80k]
 F --> J[90k]
 F --> K[80k]
 C --> L[85k]
 C --> M[85k]
```

Illustrative counts, not measured.

## Hardware routing

```mermaid
flowchart TD
 A[Block and residency metadata] --> B[Estimate CPU cost]
 A --> C[Estimate GPU compute and transfers]
 C --> D{VRAM sufficient?}
 D -->|No| E[CPU or batching]
 D -->|Yes| F{GPU cheaper?}
 B --> F
 F -->|Yes| G[CUDA backend]
 F -->|No| E
 G --> H[Ordered output]
 E --> H
```
