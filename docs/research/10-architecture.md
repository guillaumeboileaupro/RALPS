# Target architecture

```mermaid
flowchart TD
 A[Numeric input] --> B[Core ordering and bounds]
 B --> C[Dual grid and exact union]
 C --> D[Cost model]
 D --> E[CPU Rayon]
 D --> F[CUDA GPU]
 E --> G[Ordered scatter and recursion]
 F --> G
 G --> H[Leaf sort and output]
```

Proposed workspace: ralps-core owns ordering, grids and invariants; ralps-cpu owns Rayon and scratch; ralps-gpu owns device kernels and transfers; ralps-bench owns seeded inputs and evidence. Core must not depend on GPU. GPU is optional. See DEV_PLAN.md for P01-P12 dependencies. Workspace migration is pending.
