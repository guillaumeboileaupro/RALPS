# RALPS architecture

## Component boundaries
| Component | Responsibility | Must not own |
|---|---|---|
| ralps | Sort API and routing between backends | Backend implementation, benchmarks |
| ralps-core | Numeric ordering, bounds, grids, exact histogram, candidate scoring | Threads or device runtime |
| ralps-cpu | Rayon execution, private counts, offsets, scratch and leaf sorting | GPU device context |
| ralps-gpu | wgpu (Vulkan) buffers, compute shaders, scans, synchronization; CUDA toolchain probe | CPU scheduling policy |
| ralps-bench | Generators, manifests, baselines, raw results | Production sorting decisions |
| experiments | Python analytical models and plots | Empirical claims without raw evidence |

`ralps-core` contains the validated configuration, the error types, the key order, the reference oracle,
the region bounds, the union of both grids, its exact histogram, both marginals and the output offsets of the bins and of each worker in each bin, the scalar scatter, the primary and scratch buffers, the target load, the uncalibrated cost score of a split, the partitions of contiguous cells, the quantile and radix fallback boundaries, the leaf reasons of a node, the depth and memory bounds of a block and the sequential recursion of a block. `ralps-bench` contains the seeded uniform,
log-uniform, normal, lognormal, exponential, Pareto, Zipf, multimodal, duplicates, constant and cluster
generators. Keys can be arranged in ascending or descending order, hashed and recorded in a manifest. `ralps-cpu` contains its pool of worker threads, the private histograms of the chunks of a node, their sum, the parallel scatter, the parallel recursion of a block, a parallel samplesort and the detection of the instruction sets, and `ralps-gpu` has no implementation yet. `ralps` exposes only the reference sort.

Dependency rules, checked by `tests/workspace_boundaries.rs`:

- `ralps-core` has no dependencies.
- Only `ralps-cpu` depends directly on an external package, which is Rayon. The test lists every reviewed external package, including the indirect ones.
- `ralps-cpu` and `ralps-gpu` depend on `ralps-core` and never on each other.
- `ralps` includes `ralps-gpu` only with the `gpu` feature. The default build does not contain it.
- Commands run at the root skip `ralps-gpu`. Use `--workspace` to check every crate.
- No production crate depends on `ralps-bench`.

All crates of the workspace forbid unsafe code, which the same test checks. Rayon and the packages it uses contain unsafe code. A crate that later needs it must change this rule in a reviewed task.

This rule also blocks code for one instruction set. Rust 1.98.0 needs an `unsafe` block to call an AVX2 function
from a function without AVX2, even after a check at run time. The detection itself is safe code.

```mermaid
flowchart TD
 API[Sort API] --> R[Router]
 R --> C[CPU backend]
 R --> G[GPU backend]
 C --> K[Core partition contract]
 G --> K
 K --> O[Ordering]
 K --> H[Dual grid histogram]
 K --> P[Candidate scoring]
 C --> S[Scratch and scatter]
 G --> D[Device buffers and kernels]
 B[Benchmark harness] --> API
```

## Contracts
- KeyOrder (`SortKey`): compare and preserve original bits; integer natural order, float total_cmp. The trait is sealed to the six types of R01.
- Oracle (`check_sorted`): accept an output only if it is ordered and has the same multiset of bit patterns. It does not call the reference sort.
- Bounds: smallest and largest key of each ordered region present in a block, or nothing for an empty block. Regions separate NaN, infinite, finite and zero keys. Merging is associative and commutative, so chunks can be reduced in any order.
- Grid: sorted deduplicated boundaries, exhaustive interval membership. Candidates are built per region on magnitudes. Linear candidates are exact for integers and rounded for floats. Geometric candidates are approximate, are clamped to the region bounds, and can differ in their last bits between platforms. `RegionGrid` clips, sorts and deduplicates any candidates in the total order, so its boundaries are strictly increasing by construction.
- Generators: keys depend only on the distribution parameters, the count and the seed. They use integer and basic IEEE 754 operations, so the same arguments give the same bits on every platform. `ln` and `exp` are implemented in the crate, because system libraries can differ in their last bits. Values outside the key range are drawn again. `duplicates` and `constant` keep original bits, so they accept NaNs, infinities and both zeros. Invalid parameters return `GeneratorError`.
- Input manifest: `InputSpec` holds everything that determines an input. `Input` adds the keys and the SHA-256 of their little-endian bits. Each manifest line is one JSON object with the key type, count, seed, order, distribution parameters and hash. Key parameters are recorded as bits, so a line is enough to generate the input again and check it. `crates/ralps-bench/tests/data/reference_inputs.jsonl` records 78 small inputs that the tests reproduce. Its parameters are not the benchmark parameters.
- Scaling measurements: `measure` of `ralps-bench` times the standard sort, the sequential recursion and the parallel one on the same keys, in a random order for each repetition. It checks every output outside the measured time, and a wrong output returns an error instead of a time. `time_root_split` times the passes of the first split. `time_recursion` times the parts of a whole recursion on one thread, and `time_kernels` the parts of a count and a scatter. `time_memory_passes` times a read, a copy, the parallel count and the parallel scatter of a block with the threads of a pool.
- Histogram: checked counts summing to input length. `BlockGrid` numbers the cells of all regions in ascending key order. `Histogram` finds the cell of each key with `cell_of`. A region grid with enough cells has an index of at most `INDEX_ENTRIES_PER_CELL` entries per cell, which gives the few boundaries that can be at or below the key, and these boundaries are counted without branches. Other grids use one binary search. `Partition::bin_of_cell` reads the bin of a cell from a table. A key outside the bounds returns `KeyOutsideBounds` and no partial histogram. Chunks counted on the same grid can be merged in any order. The linear and geometric histograms are sums of union cells, so the keys are not read again. Grids that are not nested return `InvalidBoundaries`.
- Private histograms: `count_chunks` of `ralps-cpu` counts each chunk of a node in its own histogram, with one task per chunk. The workers share no counter. The histograms are in chunk order and do not depend on the number of workers. If several chunks have a key outside the bounds, the result is the error of the first one. `reduce_counts` adds these histograms cell by cell, with one task per range of cells, and keeps them for the offsets. Rows of another length return `CountMismatch` before any addition, and a sum above 64 bits returns `ArithmeticOverflow`.
- Score: `TargetLoad` gives the target C = ceil(n/(kp)) and the overload limit with exact integer arithmetic. `CostModel` estimates a split from the bin counts with uncalibrated coefficients. `CostModel::for_node` keeps every worker only for a node above the overload limit of its block, and gives one worker to the other nodes, which are single tasks, and `SplitEstimate::accepts` requires two nonempty bins and savings above the cost. Negative, NaN or infinite coefficients and nonfinite estimates reject the split.
- Fallback: `sample_keys` takes an evenly spaced sample, `quantile_candidates` takes boundaries at its quantiles and `radix_candidates` at the leading digit of an order-preserving encoding. `BlockGrid::from_candidates` turns any boundaries into a grid, which must be counted exactly before a scatter.
- Node: `check_node` returns the leaf reason of a node before profiling: at most one key, constant keys, a small node or the depth limit. `choose_split` returns the chosen candidate, or `NoProgress` or `NotProfitable`. With `BlockSettings::detect_presorted`, `sort_block` calls `presorted_leaf` on the root before the bounds: an ascending block is one `Sorted` leaf (or `Constant` when its ends are equal) and a descending block one `Reversed` leaf, which `sort_single_leaf` reverses. The parallel `sort_block` checks the order on the pool with `key_order_chunks` (P13.1). With `BlockSettings::standard_max_keys` above 0, both `sort_block` first call `standard_leaf`: a block of more than one key and at most that many keys is one `Standard` leaf sorted by `reference_sort`, before the presortedness check and outside the pool (P13.2; `ralps_cpu::MEASURED_STANDARD_MAX_KEYS` is the value measured on the development laptop). With `BlockSettings::sampled_splitters`, every node also counts the grid of sampled splitters (the quantiles of `SAMPLE_KEYS_PER_CELL` sample keys per cell, as many bins as the union grid has cells), and its partition competes under the same score; off by default, because the extra count made the recursion slower (P13.3). `LeafReason::needs_sort` is false only for at most one key, constant keys and `Sorted`.
- Memory: `MemoryPlan` bounds the depth of a block by min(max_depth, n-1), its scratch by one array of n keys and the metadata of one depth-first path by depth + 1 nodes with at most `max_union_cells` cells. `reserve_scratch` allocates the scratch only within a `MemoryBudget`, and returns `LeafReason::MemoryBudget` otherwise, so the block becomes one leaf.
- Recursion: `sort_block` sorts one block on the calling thread. `BlockSettings` holds the configuration, the score, the target load, the optional fallback grids and the memory budget. It reports each leaf in position order through a callback and returns the number of splits and copied keys. Rejected candidates are released before the offsets are allocated. `Buffers::publish` copies a finished scratch leaf to the primary array. An internal error leaves the keys unspecified. The parts are reusable by a backend: `open_block` checks the root and allocates the scratch, `BlockNode` is a node with exclusive access to its positions in both arrays, and `NodeSteps` holds the passes that a backend can run in its own way. The children are cut from their parent and must cover it, otherwise the result is `InvalidLeaves`.
- Parallel scatter: `scatter_chunks` of `ralps-cpu` has the checks, the output and the errors of `scatter`, with one task per chunk. It cuts the output into one exclusive slice per chunk and bin, so the compiler proves that the writes are disjoint. The table of METHOD.md Section 12 lists the memory that each parallel step writes.
- Parallel recursion: `sort_block` of `ralps-cpu` returns the output, the leaves and the totals of the sequential recursion for every number of workers. It splits the nodes above the overload limit one after the other with parallel bounds, counts and scatter. It groups the other nodes into independent tasks that never wait. The callback receives the leaves on the workers in any order, and must not call Rayon. `block_plan` adds one depth-first path per worker, the waiting tasks and the output slices of one scatter to the memory plan. The first internal error in position order is returned after every task has finished.
- Parallel samplesort: `samplesort` of `ralps-cpu` returns the output of `reference_sort` for every number of workers. It splits a block by 255 sampled splitters in an implicit tree, keeps the bucket of each key in one byte, scatters each chunk into exclusive slices of one scratch array, and sorts each bucket by `reference_sort` or splits it again ([samplesort](docs/research/39-samplesort.md)). The keys equal to a splitter that occurs twice or more among the 255 go to an equality bucket, which is neither sorted nor split again ([equality buckets](docs/research/42-equality-buckets.md)).
- Partition: ordered contiguous ranges, exact counts, exclusive offsets. `Partition` groups consecutive union cells into bins: one bin per cell, one bin per linear or geometric cell, or coalesced bins up to the overload limit. It maps a cell to its bin for the scatter and groups the chunk counts the same way. `choose_partition` returns the accepted candidate with the smallest predicted time, or none for a leaf. `BinOffsets` computes the first output position of each bin with checked prefix sums. The ranges are adjacent and cover the block. A position that does not fit `usize` returns `ArithmeticOverflow`, and counts that do not sum to the number of keys return `CountMismatch`. `WorkerOffsets` splits the range of each bin between the workers in chunk order, from one count row per chunk. It first checks the number of rows, the length of each row and that each row sums to its chunk length. The worker ranges are then adjacent in the order bin, then worker, and cover the block. `scatter` copies the keys of each chunk into the ranges of its worker on the calling thread, with one cursor per bin. The output is the stable order of the keys by bin. Before any write, it checks the number of chunks, the length of each chunk and the output length. A key that finds no position left in its range returns `RangeExhausted`, and the incomplete output must not be used. Rust borrows guarantee that the output does not overlap the chunks. The generator tests scatter every protocol distribution with equal, single, uneven and empty chunks. Because `scatter` is generic, a test moves the index of each key instead of the key and checks that the result is a permutation that keeps every bit.
- Scratch: checked capacity, exclusive ownership, no overlapping writes. `allocate_scratch` returns `None` instead of aborting when the memory is not available. `Buffers` pairs the primary and scratch arrays of a block, gives the source and target of a scatter as two borrows of the same positions, and reconciles the leaves held by the scratch array into the primary array. Leaves that do not cover the block exactly once return `InvalidLeaves` before any copy.
- Backend: sort with explicit configuration and typed failure.
- Telemetry: phase times, counts, depth, fallback reason and bytes moved.

## Data flow
Reduce bounds, construct linear and geometric grids, count union, derive marginal counts, score candidate, scan offsets, scatter, recurse, sort leaves, reconcile buffer ownership. Each stage validates its input contract before publishing output.

## Configuration
`SortParameters::validate` is the only way to obtain a `SortConfig`. It requires:

| Parameter | Constraint | Reason |
|---|---|---|
| `grid_intervals` (B) | at least 2, and 2B must fit in `usize` | Lemma 7, cell count |
| `small_node_keys` (s) | at least B | Lemma 9 |
| `chunk_keys` (g) | at least B | Lemma 9 |
| `max_depth` | at most 64 | Lemma 7 for 64-bit integers with B = 2, bounded call stack |

The default values are starting points for experiments. They are not calibrated.

## Error model
`SortError::InvalidConfig` reports a caller error. `SortError::Internal` reports a broken contract from
METHOD.md, which is a defect in RALPS. A rejected split or an exhausted memory budget is not an error,
because the leaf sort handles it. Device errors will be added with the GPU backend.

Reject invalid configuration and overflow. Fall back on no progress, small blocks, depth or cost limits. Device failure must not silently return partial output. Preserve original input until a successful result can be committed or document destructive API semantics explicitly.

## Concurrency
One shared Rayon pool; avoid nested oversubscription. `CpuPool` owns the workers of the CPU backend. `CpuPool::new` starts exactly the requested number of workers, and `CpuPool::shared` starts one pool per process on its first call. `CpuPool::run` runs a task on the workers, and nested or concurrent calls add no thread. A number of workers above the limit of Rayon, or threads that cannot start, return a `PoolError`. The pool is separate from the global pool of Rayon, so a program that uses both can have more busy threads than processors. Private histograms and prefix offsets reserve disjoint write regions. Work stealing schedules independent children. GPU kernels synchronize before host reads. No unsafe optimization before scalar oracle and ownership review.

## Instruction sets
The program detects the instruction sets at run time, so one build runs on processors with and without AVX2. `SupportedIsa::detect` of `ralps-cpu` returns the fastest supported set, and the scalar code is always supported. `SupportedIsa::new` requests one set for a test or a comparison. An unsupported set returns `UnsupportedIsa` and is never replaced silently. Only these two functions create a `SupportedIsa`, so a function that receives one can use the instructions. No code uses the detected set yet, and the sort is still scalar.

## Memory
Account for input, scratch, histograms, boundaries, offsets, recursion metadata and device staging. Check all size arithmetic. Bound depth and total scratch. Ping-pong ownership must reconcile into final output.

## Observability
Record fallback reasons, per-level occupancy, maximum task size, CV, phase durations and actual workers. Benchmark telemetry is optional in production but mandatory in experimental runs.

## Deployment
CPU build must work without CUDA. GPU feature and toolchain are optional. The CPU backend uses Rayon 1.12.0, which requires Rust 1.80 or later. The minimum Rust version of the workspace is not verified. The GPU backend is wgpu 31.0.1 over Vulkan, with the features `std`, `vulkan` and `wgsl` only. The program `gpu_check` of `ralps-gpu` lists the Vulkan adapters and checks that the shaders of the chosen one compute with u64. The program `cuda_check` of `ralps-gpu` reports whether `nvcc`, the NVIDIA driver and a device are present, and exits with status 2 when one is missing.
