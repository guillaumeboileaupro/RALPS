# RALPS - Recursive Adaptive Linear-Logarithmic Parallel Sort

**Start here: [Complete method specification](METHOD.md)**

[Worked numerical examples](docs/research/11-worked-examples.md) | [Algorithm diagrams](docs/research/12-method-diagrams.md)

**Recursive Adaptive Linear-Logarithmic Parallel Sort**

Research into adaptive numeric sorting using simultaneous linear and logarithmic histograms, recursive load balancing and ordered parallel placement. Rust is the primary language. CPU and CUDA GPU backends are planned. No performance superiority has been established.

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
The Rust reference sort and analytical scripts are retained as bootstrap material. The adaptive engine is not implemented. Run cargo test and python3 -m unittest discover -s experiments to check the existing baseline. No execution is claimed here.

## Interactive analytical models
- [Dual grid](experiments/dual-grid.html): compare exact expected bin populations.
- [Recursive load](experiments/recursive-load.html): explore overload and depth.
- [Scaling](experiments/scaling.html): explore speedup and overhead.
- [GPU transfer](experiments/gpu-transfer.html): compare bandwidth models.
- [General simulator](experiments/simulator.html).
Open locally in a browser. These are analytical illustrations, not measured benchmarks.

## Conversation archive
- [Chronological research discussion](docs/research/chat-archive.md)
- [Interactive conversation companion (offline HTML)](experiments/chat-interactive.html)
