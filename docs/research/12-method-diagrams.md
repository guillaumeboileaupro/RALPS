# Method diagrams

```mermaid
flowchart TD
 A[Input numeric block] --> B[Reduce local bounds]
 B --> C{Constant or small?}
 C -->|Yes| Z[Terminal sort or return]
 C -->|No| D[Linear boundaries]
 C -->|No| E[Logarithmic boundaries]
 D --> F[Sorted unique union]
 E --> F
 F --> G[One exact union counting pass]
 G --> H[Marginal and candidate counts]
 H --> I{Profitable ordered split?}
 I -->|No| Z
 I -->|Yes| J[Exclusive offsets]
 J --> K[Parallel scatter]
 K --> L[Ordered children]
 L --> M{Overloaded child?}
 M -->|Yes| B
 M -->|No| Z
 Z --> N[Reconcile output buffer]
```

```mermaid
sequenceDiagram
 participant C as Coordinator
 participant W as Workers
 participant S as Scratch
 C->>W: Reduce bounds
 W-->>C: Local extrema
 C->>W: Broadcast union boundaries
 W-->>C: Private exact counts
 C->>C: Select partition and prefix offsets
 C->>W: Assign disjoint write ranges
 W->>S: Scatter keys
 C->>W: Schedule recursive children
 W-->>C: Sorted leaf ownership
 C->>S: Reconcile final output
```
