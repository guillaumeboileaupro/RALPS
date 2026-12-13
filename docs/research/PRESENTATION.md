# Solution presentation - reconstructed diagrams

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
