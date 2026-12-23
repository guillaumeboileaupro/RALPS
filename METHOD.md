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

**Score contract (R07, R08).** The score uses uncalibrated coefficients in arbitrary work units. It
makes no performance claim.

- Target: C = ceil(n/(kp)) with p >= 1 and k >= 1. A child is overloaded when it has more than
  floor(C(100+t)/100) keys, for a tolerance of t percent. The arithmetic is exact.
- A leaf of m keys costs c_cmp m log2 m on one worker, and 0 when m < 2.
- A split of m keys into b bins costs c_search 2m log2 b for the two searches, c_move 4m for the four
  passes of Lemma 8, and c_cell b for the metadata. The work is divided by the workers of the node.
- The workers of a node are p when it has more keys than the overload limit of its block, and 1
  otherwise. A large node is split by all the workers, while a smaller node is one task on one worker,
  which also sorts all its children. The rule depends only on the sizes, so the splits do not depend on
  the schedule.
- Before the split, the node is one leaf. After it, the time is the larger of the total leaf work of
  the children divided by the workers of the node and the largest child leaf. The savings are the difference.
- The predicted time of a candidate is its cost plus its time after the split. A split is accepted
  only if it has at least two nonempty bins and savings > cost.
- Coefficients must be finite and not negative, and the estimates must be finite. Otherwise the split is
  rejected, including when finite coefficients overflow.

With all coefficients equal to 1 and one worker, an even split never pays: it saves m log2 b
comparisons and costs at least 2m log2 b searches. This agrees with the corollary of Lemma 9.
`crates/ralps-core/tests/cost_score.rs` checks the contract, including Example B of
`docs/research/11-worked-examples.md`.

**Partition contract (R07).** A candidate is given by the first union cell of each bin. The first cells
start at 0, increase strictly and stay below the number of cells. Each bin count is the sum of its
cells, so no key is read again, and the bins keep the cell order.

- The union candidate has one bin per cell. The linear and geometric candidates group the union cells
  of each of their cells, so their counts are the marginals of Lemma 2.
- Coalescing scans the cells in order. It closes a bin before a nonempty cell that would take it above
  the overload limit, and empty cells join the open bin. A cell above the limit is a bin on its own,
  which the recursion can refine. This gives the fewest bins in which every bin with two or more
  nonempty cells is within the limit.
- The chunk counts are grouped like the node counts, so the scatter uses the same bins in both passes.
- Among the candidates that the score accepts, the one with the smallest predicted time is chosen. Ties
  keep the first. If none is accepted, the node is a leaf.

`crates/ralps-core/tests/partitions.rs` compares coalescing with every grouping of small inputs.

**Fallback contract (R07).** Quantile and radix candidates give new boundaries. They become a grid
like any other candidates: each goes to its region, where it is clipped, sorted and deduplicated.

- A sample is taken at evenly spaced positions, so it depends only on the keys and its size. Quantile
  boundaries are the keys of rank i*len/bins in the sorted sample, for 0 < i < bins.
- Radix boundaries use an encoding whose unsigned order is the total order. The digit starts at the
  highest bit in which the block bounds differ and has at most 16 bits. Each boundary is the smallest
  key with its digit value, so for positive normal floats the cells are those of Lemma 11.
- The new grid must be counted exactly over all keys before a scatter. The sample only chooses
  boundaries. The counted grid then competes with the other candidates under the score.
- The fallback grids cost two more counting passes. They are counted only if the best group of union
  cells leaves a child above the overload limit of the whole block, or if the split is refused and the
  node itself is above this limit.

`crates/ralps-core/tests/fallback_grids.rs` checks the counts against the sorted keys, and a cluster
that the union grid leaves in one cell.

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
input remains intact. The parallel scatter is in Section 12.

The scatter creates ordered but internally unsorted blocks. Adjacent blocks cannot contain inverted keys because their intervals are disjoint and ordered.

## 7. Recursive adaptation

For every overloaded child, repeat bounds reduction, simultaneous profiling, candidate selection and scatter using that child's own bounds. The global distribution is not assumed to describe local density.

Terminate on constant total-order keys, singleton, small leaf, maximum depth, no progress, memory budget or unfavorable predicted cost. Sort remaining leaves using a reference comparison sort initially; evaluate local radix later.

**Recursion contract (R08).** The root has depth 0 and each child has the depth of its parent plus one.

- `max_depth` is finite. A node at `max_depth` is a leaf. The configuration accepts at most 64.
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

`check_node` tests, before profiling and in this order: at most one key, constant keys, a small node
and the depth limit. A constant node is therefore never sorted, even when it is small or at the depth
limit. Constant means that every key has the same bits, so -0 and +0, or two NaN payloads, are not
constant. After profiling, `choose_split` returns the chosen candidate, or `NoProgress` when no
candidate has two nonempty bins, or `NotProfitable` otherwise. Only the first two leaf reasons skip the
leaf sort. The score cannot see that a constant child costs nothing to sort, so it may keep copies of
one key with a few other keys in a leaf that is sorted. `crates/ralps-core/tests/progress_guards.rs`
checks these rules and Lemma 5 with a test recursion on adversarial inputs.

**Skew limits (R07, R08).** The output is sorted for every input, but balance is not guaranteed. A leaf
above the overload limit of the root can remain, and it is one sequential sort (Lemma 10). The causes are:

- Two adjacent keys, such as 7 and 8, have no boundary between them (Lemma 6).
- One key has most of the copies in a node. A split would isolate them in a constant child that is free,
  but the score counts this child as a leaf sort and refuses the split.
- A few keys far from a dense cluster leave the cluster in one cell of both grids. The quantile grid
  splits it, because it follows the keys. The sample positions are fixed, so keys chosen at these
  positions defeat it, and the node is then one leaf.
- Nested clusters lose only a part of their keys at each level, so the grids alone can reach the depth
  limit before the cluster is small.

`crates/ralps-bench/tests/recursion_skew.rs` reproduces each cause with `sort_block`. It also checks that smooth distributions leave no overloaded leaf to sort.

`sort_block` in `crates/ralps-core/src/recursion.rs` is the sequential recursion of this section. It
visits the children in position order on the calling thread. `crates/ralps-core/tests/block_recursion.rs`
checks every sequence of up to 6 keys over 5 values, the six key types, the leaf reasons and the budget.

Independent leaves are scheduled through work stealing. Large children can themselves use parallel profiling and scatter. Avoid nested oversubscription. A worker need not own a fixed numeric interval for the entire execution.

## 8. Output and buffer ownership

After all leaves are sorted, their concatenation is sorted without a comparative merge. This does not imply zero copying: ping-pong buffers can leave different leaves in different buffers. The implementation must reconcile ownership into one output array and include this traffic in measurements.

**Ownership contract (R14).** A block has a primary array, which holds the input and must hold the
output, and a scratch array of the same length.

- A node owns the same positions in both arrays. The root is in the primary array. A scatter reads the
  positions of a node in one array and writes them in the other, so a node at depth d is in the primary
  array when d is even and in the scratch array when d is odd.
- Children own disjoint positions inside their parent, so no two nodes write the same position.
- If the scratch array cannot be allocated, the block is sorted by the leaf sort, which needs no scratch.
- At the end, the leaves must be in position order and cover the block exactly once. Otherwise nothing
  is copied and the result is an internal error. Each leaf in the scratch array is copied once to the
  same positions of the primary array. The number of copied keys is R in Lemma 8.
- The recursion copies each scratch leaf as soon as it is sorted. It keeps no list of leaves, which could
  need memory proportional to n that the plan does not count. Instead, both arrays of a node are cut at
  the same positions into its children, and the children must cover the node exactly. By induction, the
  leaves cover the block once, in any order of execution. Otherwise the result is an internal error, and
  the contents of the primary array are not specified.

`crates/ralps-core/tests/buffer_ownership.rs` checks this contract with a test recursion that leaves
sorted leaves in both arrays.

**Memory bounds (R08, R14).** Before the recursion, `MemoryPlan` bounds a block of n keys whose nodes
have at most c cells. `max_union_cells` gives c = 7(2B-1) for the union grid. A fallback grid can have
more cells, so its caller must pass its own c.

- The depth is at most D = min(max_depth, n-1), by Lemma 5.
- The only scratch is one array of n keys, allocated once. Children reuse the positions of their parent.
- During its scatter, a node with k chunks, c cells and b bins holds at most c boundary keys, an index
  of at most 8c values of 4 bytes, (k+1)c cell counters, k b bin counters, the 2b+1 values of its
  partition and the bin of each of its c cells, b+1 bin positions, and
  (k+1)b ranges of two positions: one per chunk and bin, and the cursors of one chunk. Counters and
  positions take 8 bytes. Structures of constant size, spare capacity, allocator overhead and the
  candidates that are not chosen are not counted.
- A depth-first path holds the metadata of at most one node per depth. A child has no more chunks than
  the root, which has ceil(n/g), so the path holds at most D+1 times the metadata of a root with c cells
  and c bins.
- Every size is checked. A size that does not fit in `usize` gives no plan.

`reserve_scratch` allocates the scratch only if the scratch and metadata of the plan fit in the
`MemoryBudget`. The plan has the key type of the scratch, because its sizes depend on it. Otherwise, or
when the memory is not available, the reason is `MemoryBudget` and the block is one leaf, sorted without
scratch. A block with at most one key or constant keys needs no scratch, so it is checked first. These
bounds hold for one depth-first path with a sequential scatter. Section 12 adds the paths of parallel
tasks and the output slices of a parallel scatter.
`crates/ralps-core/tests/memory_bounds.rs` checks the sizes by hand and the budget limit. Its test
recursion measures the structures of each split node, compares them with the model, and stays within the
depth and metadata of its plan.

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
production histogram. `crates/ralps-bench/tests/membership_oracle.rs` compares the production grids and
histograms with the interval definition of Section 4. This oracle has its own key order and regions.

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
independent owner map. `crates/ralps-core/tests/worker_offsets.rs` checks the production ranges of
`WorkerOffsets` against the same definition. `crates/ralps-core/tests/scalar_scatter.rs` checks the
production scatter on one thread against a stable sort by bin, including the cursor check.
`crates/ralps-bench/tests/scatter_distributions.rs` repeats this comparison for every protocol distribution,
with uneven and empty chunks, empty bins and hot bins. `crates/ralps-core/tests/scatter_permutation.rs`
checks (b) and (c) on the production scatter: it moves the index of each key with the same offsets, so
the output gives the permutation. Each index appears once, each lands in the range of its worker and
bin, and the moved keys keep their bits. No test runs threads yet.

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
It does not verify a scheduler. The sequential recursion of the core is checked by its own tests (Section 7).

## 11. Complexity and physical limits

These are analytical bounds, not measurements. They describe the reference method of Sections 3 to 8.

**Notation.** n keys of w bytes, B intervals per grid, p workers. D is the largest depth of the
recursion tree. Nodes with at most s keys go directly to the leaf sort. A node with m keys uses
ceil(m/g) chunks of at most g keys. The number of regions is constant, so a node has O(B) cells.

### Memory traffic

Each pass over m keys has a fixed cost in key bytes:

| Node | Passes | Key bytes |
|---|---|---:|
| Split | Read for bounds, read for counts, read and write for scatter | 4mw |
| Rejected after counting | Read for bounds, read for counts | 2mw |
| Constant or without interior boundary | Read for bounds | mw |
| Small or at the depth limit | None before the leaf sort | 0 |

Let S, J and C be the total keys in nodes of the first three kinds. Let R be the number of keys whose
leaf ends in the scratch buffer and must be copied to the output. Let Q_leaf be the leaf sort traffic.

Lemma 8 (traffic): Q = w(4S + 2J + C + 2R) + Q_leaf, and Q <= 4nw(D+1) + Q_leaf.

Proof. The equality sums the table and one read and one write for each copied key. Nodes at the same
depth hold disjoint keys, and every split node has depth less than D, so S <= nD. Rejected and constant
nodes are leaves, so J + C <= n. Each key is copied at most once, so R <= n. The sum is at most
4nD + 2n + 2n keys. QED.

The bound is reached when every leaf is rejected after counting at the same odd depth. If the root
splits, the passes before the leaf sorts cost at least 4nw.

- Q counts logical key bytes. A cache that loads a line before writing it can add mw to each scatter.
  Nodes that fit in cache cause less memory traffic.
- The scatter needs the bin of each key again. The reference method repeats the search. Storing a bin
  index of b bytes avoids that search but adds 2mb bytes per split.
- Boundaries, counters and offsets are counted as metadata below.

### Work

Lemma 9 (work): if s >= B and g >= B, then W = O(nD log B + sum_i m_i log m_i), where m_i are the leaf
sizes and each leaf uses a comparison sort.

Proof. A split or rejected node with m keys costs O(m) for bounds, O(m log B) for the count and scatter
searches, O(B log B) for the grid and its index of at most 8 entries per cell and O(B ceil(m/g)) for private counters and offsets. Such a node has
m > s >= B, so B log B <= m log B. Since g >= B, B ceil(m/g) <= m + B <= 2m. The node cost is
therefore O(m log B). Summing over depths gives O(nD log B), plus O(n log B) for rejected nodes. A
rejected node has m > B, so its leaf term covers this last cost. Constant nodes also have
m > B >= 2 and cost O(m), which their leaf term covers. QED.

Both conditions matter. Without them, up to n-1 splits can each pay for O(B) metadata, which gives
O(nB) work.

Corollary: if max_depth = O(1 + log n / log B), then W = O(n log n) for every input. Coalesced and
unbalanced partitions are included. With perfect balance, about log n / log B levels each cost log B
per key. The comparison count is therefore still of order n log n. Any gain over a comparison sort must
come from parallelism, memory behavior, constant factors or a different leaf sort.

### Span

Lemma 10 (span): assume chunks run in parallel, counters and offsets use parallel reductions and
scans, and leaves are sequential. Let m_max be the largest leaf. Then

span = O((D+1)(g log B + B log B + log n) + m_max log m_max).

Proof. A chunk costs O(g log B) in each pass. Forking, reducing and scanning at most n chunks and O(B)
bins adds O(log n + log B). Sequential grid construction and scoring cost O(B log B). A path from the
root crosses at most D+1 profiled nodes and ends in one leaf. QED.

One large leaf can dominate. If the root split is rejected, the whole input goes to one sequential
leaf sort, and the span is at least the cost of that sort. With a comparison sort, this is
Theta(n log n) in the worst case. It can be O(n) for favorable inputs, such as keys that are already
sorted. The same limit applies to a large leaf at the depth limit. A parallel leaf sort would remove
it. That choice belongs to the CPU phases.

### Time

For work W, span T_inf and any scheduler, T_p >= max(W/p, T_inf). A greedy scheduler gives
T_p <= W/p + T_inf (Brent's bound). Speedup over the one-worker execution is at most
min(p, W/T_inf). The largest indivisible task is one part of T_inf, so it gives a weaker lower bound.

If Q_mem bytes actually reach memory of bandwidth beta, then T_p >= Q_mem/beta for every p. More
workers cannot remove this limit, even with perfect balance.

`tests/cost_bounds_contract.rs` counts key accesses in a sequential reference with two buffers. It
checks Lemma 8 and the search and metadata counts used by Lemma 9. It does not measure time, cache
behavior or parallel execution.

## 12. CPU and GPU

**Private histograms (R05, R10).** A node is cut into chunks of g keys, and the size of a chunk does not
depend on the number of workers. Each chunk is one task with its own counters, so no counter is shared.
The k histograms are kept in chunk order for the offsets of Section 6, and they use k c counters for c
cells, as in the memory bounds of Section 8. `crates/ralps-cpu/tests/private_histograms.rs` compares them
with a direct count for 1, 2, 3 and 8 workers.

**Reduction (R05, R10).** The counts of a node are the sums of the k histograms, cell by cell. Each task
owns a range of 128 cells and adds this range of every histogram, so the workers write disjoint parts of
one array of c counters. These are the c remaining cell counters of Section 8. Integer sums do not depend
on their order, so the result is the same for every schedule. The lengths are checked before any
addition. After that, the only possible error is an overflow, which occurs exactly when the true sum of
a cell does not fit in 64 bits. A task adds k rows one after the other, so the span of this step is
O(k) for a fixed range, and not the O(log n) that Lemma 10 assumes for the reduction. The lemma therefore
does not apply to this step as it is written. `crates/ralps-cpu/tests/reduced_counts.rs` checks the sums
in 128 bits and the errors for every order of the rows.

**Scatter (R06, R10).** `scatter_chunks` runs one task per chunk. Before any write, it makes the checks of
the sequential scatter. It then cuts the output into one exclusive slice for each range R(t,j) of
Section 6. The slices are adjacent in the order bin, then chunk, so they are obtained by successive cuts
of the array. A task owns the slices of its chunk, one per bin, and copies its keys to the front of them.
A key that finds an empty slice is the cursor error of Section 6. The output is therefore the output of
the sequential scatter, and the error is the one of the first chunk that has one.

The slices use k b pointers and lengths for k chunks and b bins, instead of the b cursors of the sequential
scatter. Cutting the output takes O(k b) sequential steps, like the computation of the offsets.
`crates/ralps-cpu/tests/disjoint_scatter.rs` gives each key its position in the input. It checks that every
output position is written once in stable order for 1, 2, 3 and 8 workers, with empty and hot bins, that an
error never writes in the range of another chunk, and that the positions after the keys do not change.

**Disjoint writes (R06, R10).** Each parallel step writes only in memory that one task owns:

| Step | Memory written by a task | Why no other task can write it |
|---|---|---|
| Bounds | Its own partial bounds | Local value, returned to be merged |
| Private counts | The histogram of its chunk | Local value, returned in chunk order |
| Reduction | A range of 128 total counters | Exclusive part of the array |
| Scatter | The slices of its chunk | Exclusive cuts of the output |
| Tasks of the recursion | The positions of its nodes in both arrays | Exclusive cuts of both arrays |
| Totals | The shared totals, after the sort of the task | Mutex |

All crates of the workspace forbid unsafe code, which `tests/workspace_boundaries.rs` checks. The
compiler then rejects a program in which two tasks could write the same position, or one could read what
another writes. This proves the absence of data races in RALPS, but not that a key goes to the right
position, which the tests check. It relies on the unsafe code of the standard library and of Rayon, which
was not audited here.

**Scheduling (R07, R10, R14).** Let L be the overload limit of the block (Section 5). A node with more
than L keys is large.

- Large nodes are split one after the other. The bounds, the counts and the scatter of each one use all
  the workers.
- Consecutive small children of a large node are grouped into tasks of at most L keys. A task processes
  its nodes and all their descendants on one worker. A large leaf is also one task.
- A task owns its positions in both arrays and never waits for another task. Work stealing can
  therefore run the tasks in any order.
- A block with at most L keys is one task.

Every node gets the same decision as in the sequential recursion, because the counts are exact and the
target load does not depend on the workers of the pool. The output, the leaves and the totals are
therefore the same for every schedule. Only the order in which the leaves finish changes.

Lemma 12 (scheduling memory): let q = floor(n/(L+1)), D the depth bound and c the largest number of
cells. If n > L, there are at most 3q(D+1) waiting tasks and large nodes, and their lists hold at most
Dqc positions, plus one for each task.

Proof. Nodes of one depth are disjoint, so at most q of them are large. Only large nodes with depth less
than D are split, so there are at most Dq of them, each with at most c bins. Within one run of small
children, two adjacent groups have more than L keys together. A run of r keys then gives at most
2 floor(r/(L+1)) + 1 groups. A split node with l large children has at most l+1 runs. The runs and the
large children of all the nodes of one depth are disjoint, so the sum of 2 floor(r/(L+1)) + l is at most
2q. The remaining 1 for each split node adds at most q. Each depth therefore gives at most 3q groups, or
3qD in total. At most q large leaves are tasks, and at most q large nodes wait, because each of
these two sets is disjoint. The sum 3qD + 2q is at most 3q(D+1). A group of b bins stores b+1 positions.
QED.

`block_plan` adds to the plan of Section 8 one depth-first path of a node of L keys per worker, the
positions and records of Lemma 12, and (k-1)c output slices for the k chunks of the root. Only one large
node is scattered at a time, so these slices are counted once. The records that Rayon allocates are not counted. The plan is an upper
bound, not a measurement. If it exceeds the budget, the block is one leaf.

Lemma 10 does not describe this implementation. The offsets and the cuts of a large node take O(k c)
sequential steps, large nodes are split one after the other, and a large leaf is one sequential sort. `crates/ralps-cpu/tests/parallel_recursion.rs`
compares the output, the leaves and the totals with the sequential recursion for 1, 2, 3 and 8 workers,
and checks the budget at its exact limit.

**Cell search (R04).** The implementation does not do a full bisection for each key. Each region grid
with enough cells has an index of buckets on the distance d of a key to the region minimum, in the
encoding whose order is the total order: d itself below 2^p, and above the power of two of d and the
p - 1 bits after its leading one. Buckets never decrease when d grows, so the boundaries of a bucket
are consecutive, and every boundary of an earlier bucket is at or below the key. The precision p is the
largest one, at most 7, whose index has at most 8 entries per cell. Within a bucket, the cell is found
by counting the boundaries at or below the key among the next w boundaries, where w is the largest
number of boundaries in one bucket, so the count has no branch that depends on the key. Above w = 8, a
bisection of the bucket is used, which keeps the bound O(log B) of Lemma 9. The bin of a cell is then
read from a table. `crates/ralps-core/tests/cell_index.rs` compares the cell of every key, boundary and
neighbour of a boundary with a direct count, for integers and floats. The score of Section 4 still
charges log2 b per search and is not recalibrated.

**Scalar equivalence (R04, R10).** `crates/ralps-bench/tests/scalar_equivalence.rs` runs the recursion with steps
that compare the cell of every counted key with a bisection of the stored boundaries of its region, which is the search
before the index. The output, the leaves and the totals must then equal those of the sequential and parallel
recursions and the bits of the reference sort. It covers u32, u64, i32, i64, f32 and f64 keys, the eleven generated
distributions in generated and descending order, and grids of 16 and 256 intervals with the fallback grids. Any later
search, such as a vector one, must pass the same test.

**Instruction sets (R10).** The scalar code is the reference and runs everywhere. Another instruction set
is used only after a check of the processor and of the operating system at run time, and it must not change
the output. `crates/ralps-cpu/tests/isa_detection.rs` compares this check with `/proc/cpuinfo` on Linux.

CPU: Rust, Rayon, private histograms, deterministic reduction, checked offsets, SIMD only after scalar equivalence. Measure cache and NUMA effects.

GPU: CUDA, block-private histograms, scans, coalesced scatter, device-resident recursion or host metadata scheduling. Compare both approaches. Hybrid routing includes launch, synchronization, PCIe, residency and scratch capacity. Never assume GPU is faster solely from nominal bandwidth.

## 13. Research acceptance

Correctness must pass before speed comparisons. Compare linear-only, log-only, union without recursion, recursive union, quantile and radix alternatives on identical input. Compare against parallel radix, sample sort, IPS4o and CUB. Report absolute times, speedup, load imbalance, depth, bytes moved, and negative results. No measured superiority or novelty is asserted.

### Position relative to prior art

The full review and its sources are in [13-prior-art.md](docs/research/13-prior-art.md).

- Recursive equal-width splitting between local bounds was published as Spreadsort in 2002. The
  linear-only ablation is therefore a known design and must be reported as a baseline.
- Exact histograms with refined boundaries, scheduling adapted to bucket sizes and coalescing of small
  neighboring buckets are also published.
- The targeted search found no sorting method that selects a partition from the exact union of a linear
  and a geometric grid. This does not prove novelty.
- Samplesort and learned sorts derive boundaries from the data distribution. RALPS has no equivalent
  balance guarantee, because both of its grids depend only on the local bounds.

Lemma 11 (floating-point prefix grid): group positive normal binary floating-point keys by their
exponent and their k leading fraction bits. Let N = 2^k. Groups are ordered intervals, and the ratio of
the upper to the lower boundary of a group is between 1 + 1/(2N-1) and 1 + 1/N.

Proof. A group with exponent e and leading fraction j, where 0 <= j < N, is the interval
[2^e(1+j/N), 2^e(1+(j+1)/N)). These intervals are consecutive, and j = N-1 ends at the next power of
two. The ratio is 1 + 1/(N+j), which decreases from 1 + 1/N at j = 0 to 1 + 1/(2N-1) at j = N-1. QED.

A radix pass on leading bits therefore gives an almost geometric grid without a logarithm or a
boundary search. A geometric-only ablation must include this grid. The lemma does not apply to
subnormal keys. Unlike the geometric grid of Section 3, the prefix grid does not adapt to the local
bounds. `tests/float_prefix_grid_contract.rs` checks the lemma and the subnormal exception.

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
