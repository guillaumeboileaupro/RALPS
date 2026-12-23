# Research dossier
- [01-mathematics](docs/research/01-mathematics.md)
- [02-adaptive-partition](docs/research/02-adaptive-partition.md)
- [03-cpu](docs/research/03-cpu.md)
- [04-gpu](docs/research/04-gpu.md)
- [05-performance-model](docs/research/05-performance-model.md)
- [06-validation](docs/research/06-validation.md)
- [07-experiment-register](docs/research/07-experiment-register.md)
- [08-prospects-and-decisions](docs/research/08-prospects-and-decisions.md)
- [09-design-history](docs/research/09-design-history.md)
- [10-architecture](docs/research/10-architecture.md)
- [13-prior-art](docs/research/13-prior-art.md)
- [14-worker-scaling](docs/research/14-worker-scaling.md)
- [15-scalar-profile](docs/research/15-scalar-profile.md)
- [16-cell-search](docs/research/16-cell-search.md)
- [17-node-workers](docs/research/17-node-workers.md)
- [18-cache-bandwidth](docs/research/18-cache-bandwidth.md)
Research questions: does dual profiling improve balance, does recursion pay for itself, when does bandwidth dominate, and when does GPU residency justify routing? Distinguish analytical derivations, illustrative scenarios, measured results and literature evidence. The only empirical results are the [CPU worker scaling](docs/research/14-worker-scaling.md) its [profile on one thread](docs/research/15-scalar-profile.md) the [faster cell search](docs/research/16-cell-search.md) the [score of each node](docs/research/17-node-workers.md) and the [cache and bandwidth limits](docs/research/18-cache-bandwidth.md) on one laptop. They are not favorable yet.

## Scientific method and design rationale
- [Normative method and integrated diagrams](METHOD.md)
- [Worked examples](docs/research/11-worked-examples.md)
- [Algorithm design rationale](docs/research/09-design-history.md)
- [Interactive analytical experiments](experiments/README.md)
