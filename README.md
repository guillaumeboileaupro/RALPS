# RALPS - Recursive Adaptive Linear-Logarithmic Parallel Sort

**Start here: [Complete method specification](METHOD.md)**

[Worked numerical examples](docs/research/11-worked-examples.md) | [Algorithm diagrams](docs/research/12-method-diagrams.md) | [Development roadmap](DEV_PLAN.md#roadmap)

**Recursive Adaptive Linear-Logarithmic Parallel Sort**

Research into adaptive numeric sorting using simultaneous linear and logarithmic histograms, recursive load balancing and ordered parallel placement. Rust is the primary language. A CPU backend exists. A GPU backend on wgpu (Vulkan) exists behind the `gpu` feature, and the public sort does not use it; CUDA remains a prospect. No performance superiority has been established.

## What RALPS means
- **R**ecursive: a range that holds too many keys is profiled and split again.
- **A**daptive: partitions are chosen from the distribution observed in each range.
- **L**inear-Logarithmic: a linear grid (absolute distances) and a geometric grid (relative distances) are merged.
- **P**arallel: workers count and place keys without conflicts, then process disjoint ranges independently.
- **S**ort: the output is in one global order and contains exactly the input keys.

These letters describe the method. They are not performance claims.

## Principle
For each block, reduce bounds, construct both grids, count their exact union, evaluate candidate partitions, scatter using prefix sums and recursively refine overloaded ranges. Sort terminal ranges independently. Their ordering eliminates comparative merging.

```mermaid
flowchart TD
 A[Input] --> B[Bounds]
 B --> C[Linear and logarithmic grids]
 C --> D[Exact union counts]
 D --> E{Profitable split?}
 E -->|Yes| F[Ordered scatter]
 F --> B
 E -->|No| G[Leaf sort]
 G --> H[Ordered output]
```

## Scientific objectives
Test whether adaptive profiling reduces imbalance sufficiently to compensate for extra scans and memory traffic. Compare absolute time and scaling against parallel radix, sample sort, IPS4o and GPU CUB. Report unfavorable distributions as well as favorable ones.

## Documentation
- [Normative algorithm and requirements](ALGORITHM.md)
- [Research dossier](RESEARCH.md)
- [Benchmark protocol](BENCHMARKS.md)
- [Development plan](DEV_PLAN.md)
- [Task checklist](TODO.md)
- [Agent contract](AGENTS.md)
- [Analytical experiments](experiments/README.md)

## Current status
The method is specified and its lemmas have reference tests. `ralps-core` contains a sequential recursion of the method. Its score is not calibrated. `ralps-cpu` contains a parallel recursion, and a parallel samplesort that ties with the parallel standard sort of Rayon on spread keys at 10,000,000 keys and loses to it on repeated keys ([samplesort](docs/research/39-samplesort.md), [timing](docs/research/41-samplesort-timing.md)); its frequent keys now get equality buckets, checked on the correctness matrix but not yet timed ([equality buckets](docs/research/42-equality-buckets.md)). In the [scaling matrix](docs/research/25-scaling-matrix.md), 12 workers on 6 cores are 3.8 to 5.6 times faster than one at 10,000,000 keys, and faster than the Rust standard sort only from 1,000,000 keys: at 10,000,000 keys on six inputs (constant, exponential, log-uniform, lognormal, normal and uniform keys). The GPU engine sorts a block, but it is slower than the CPU at every measured size ([negative results](docs/research/30-negative-results.md)). The public API only offers the Rust reference sort.

```text
cargo test --all
python3 -m unittest discover -s experiments
```

The `gpu` feature adds the GPU crate, which computes the bounds, the histogram, prefix sums, the scatter and the leaf sort of one block with wgpu, and `device_sort` chains them into the sort of a block; the public sort does not use it yet. The default build does not need CUDA. `cargo run -p ralps-gpu --bin gpu_check` lists the Vulkan adapters and checks that the chosen one computes with u64; the GPU checks are NOT RUN when it exits with status 2. The GPU tests are ignored by default: `cargo test --release -p ralps-gpu --test gpu_device --test gpu_histogram --test gpu_scatter --test gpu_leaves --test gpu_sort --test gpu_resident --test gpu_costs --test gpu_memory --test gpu_route --test gpu_global_leaves -- --ignored --test-threads=1`. `cargo run --release -p ralps-bench --features gpu --bin gpu_baselines -- OUTPUT.jsonl` compares the GPU sort with the CPU sorts; on the development laptop it is 9 to 33 times slower than the standard sort for 1,000,000 keys on five inputs, and 467 times on sorted keys ([GPU baselines](docs/research/19-gpu-baselines.md)). `gpu_costs` measures the copies and submissions: they explain about a quarter of the time of the GPU sort ([transfer and launch costs](docs/research/20-gpu-costs.md)). `DeviceMemoryPlan` bounds the device memory of a GPU sort before it runs ([device memory](docs/research/21-gpu-memory.md)), and `hybrid_sort` routes a block to the GPU or the CPU and falls back to the CPU when the GPU fails ([routing](docs/research/22-gpu-routing.md)). `gpu_crossover` finds no size, from 256 to 2,097,152 keys, at which the GPU sort is faster on the development laptop ([crossover](docs/research/23-gpu-crossover.md)). `device_sort_with` and `gpu_crossover --global-leaf-keys N` sort a node above the leaf capacity and of at most N keys in global memory instead of splitting it; at 1,048,576 keys this takes the GPU sort from 316 submissions to 4 and from 1,046 to 260 ms, still 12 times slower than the standard sort ([global leaves](docs/research/36-gpu-global-leaves.md)). `cargo run -p ralps-gpu --bin cuda_check` reports whether the CUDA compiler, the driver and an NVIDIA device are present.

`cargo run --release -p ralps-bench --features gpu --bin correctness_matrix -- OUTPUT.jsonl` checks every sorter, the GPU included, on six key types, eleven distributions, three orders and sizes up to 1,000,000 keys against two oracles; on the development laptop all 22,176 cells pass ([correctness matrix](docs/research/24-correctness-matrix.md)). With `--samplesort`, it also runs the samplesort on each pool, and all 38,016 cells pass ([samplesort correctness](docs/research/40-samplesort-correctness.md)).

`MALLOC_ARENA_MAX=1 cargo run --release -p ralps-bench --bin scaling_matrix -- OUTPUT.jsonl` times the standard sort and the CPU recursions with 1 to 12 workers on thirteen inputs from 1,000 to 10,000,000 keys; with 12 workers the recursion beats the standard sort at 10,000,000 keys on six inputs (constant, exponential, log-uniform, lognormal, normal and uniform keys), by up to 1.71 times, and loses on the seven others, sorted keys most of all ([scaling matrix](docs/research/25-scaling-matrix.md)). With `--detect-presorted` before OUTPUT, a block already in order is one leaf: 12 workers then beat the standard sort on sorted and reverse keys at 10,000,000 keys ([presorted input](docs/research/33-presorted-input.md)). With `--standard-max-keys N`, a block of at most N keys is sorted by the standard sort; at the measured N of 100,000 (`ralps_cpu::MEASURED_STANDARD_MAX_KEYS`) every sorter ties with it up to that size ([standard threshold](docs/research/34-standard-threshold.md)). `python3 experiments/standard_threshold.py --check` recomputes N from the raw file. With `--remedies`, `scaling_matrix`, `ablation_matrix`, `raw_timings` and `gpu_crossover` turn on the presortedness check and that threshold together (and the GPU global leaves of 16,384 keys for `gpu_crossover`): up to 100,000 keys every sorter then ties with the standard sort instead of losing, 12 workers beat it on 8 of the 13 inputs at 10,000,000 keys instead of 6, and repeated keys, one thread and the GPU still lose ([remedies](docs/research/37-remedies.md)); `python3 experiments/remedies.py --check` recomputes the verdicts. With `--rayon`, `raw_timings` and `scaling_matrix` also time `par_sort_unstable_by` of Rayon on the same pool sizes, and `uncertainty` compares each recursion with it: with 12 workers at 1,000,000 keys, Rayon is faster on 20 of the 26 inputs and the recursion wins only on constant, sorted and reverse keys ([parallel baseline](docs/research/38-parallel-baseline.md)). With `--samplesort` they also time the samplesort, which `uncertainty` compares with Rayon too; `--max-other-load P` measures an input again, up to 10 times, when other programs used more than P % of the machine ([samplesort timing](docs/research/41-samplesort-timing.md)).

`cargo run --release -p ralps-bench --bin ablation_matrix -- OUTPUT.jsonl` compares the union grid with linear, geometric, sampled-splitter and prefix grids of the same number of cells in one recursion; on 1,000,000 u64 and f64 keys sampled splitters are fastest on 14 of 26 inputs and the union grid on 3, a negative result for the union grid ([matched ablations](docs/research/26-matched-ablations.md)). With `--sampled-splitters` (also accepted by `correctness_matrix`), the recursion of RALPS counts the sample grid as one more candidate at every node; it stays correct on all 22,176 cells but is 1.50 times slower in the median, a second negative result ([sampled splitters](docs/research/35-sampled-splitters.md)).

`MALLOC_ARENA_MAX=1 cargo run --release -p ralps-bench --features gpu --bin raw_timings -- OUTPUT.jsonl` writes one JSON line per measured repetition with the commit, build flags, CPU topology, caches, GPU, driver and peak memory, and checks that no field or line is missing ([raw timings](docs/research/27-raw-timings.md)).

`cargo run --release -p ralps-bench --bin uncertainty -- RAW.jsonl OUTPUT.jsonl` gives each median of such a file a 95 % interval and each speedup over the standard sort a bootstrap interval and a verdict ([uncertainty](docs/research/28-uncertainty.md)).

`python3 experiments/report_figures.py --check` checks that the report figures in `docs/research/figures` are reproduced byte for byte from the raw results of P11 ([report figures](docs/research/29-report-figures.md)).

`python3 experiments/negative_results.py --check` checks that the table of negative results is recomputed from the raw files ([negative results](docs/research/30-negative-results.md)).

`python3 experiments/review_claims.py --check` checks each registered claim of the documents against its text and the raw files ([claim review](docs/research/31-claim-review.md)).

`python3 experiments/raw_manifest.py --check` checks the manifest of the 49 raw result files and the command that wrote each one ([commands and manifest](docs/research/32-reproduction.md)); `--history` also checks each commit in a full clone.

## Interactive analytical models
Open locally in a browser. These are analytical illustrations, not measured benchmarks.

## Conversation archive
- [Chronological research discussion](docs/research/chat-archive.md)
- [Interactive conversation companion (offline HTML)](experiments/chat-interactive.html)
