# Crossover between the GPU and the CPU (P10.5)

## Result

On the development laptop the GPU sort has no crossover. For uniform u64 keys from 256 to 2,097,152, its median time
is above both the standard sort and the parallel CPU recursion at every size, in 16 of 16 comparisons. It is 14 to
276 times slower than the standard sort.

| Keys | std ms | parallel-12 ms | gpu ms | GPU split nodes | GPU submissions |
|---:|---:|---:|---:|---:|---:|
| 256 | 0.003 | 0.010 | 0.901 | 0 | 1 |
| 1,024 | 0.009 | 0.020 | 1.231 | 0 | 1 |
| 4,096 | 0.041 | 0.062 | 1.842 | 0 | 1 |
| 16,384 | 0.225 | 0.691 | 13.573 | 1 | 4 |
| 65,536 | 0.952 | 2.031 | 21.542 | 1 | 4 |
| 262,144 | 5.305 | 6.169 | 74.559 | 1 | 4 |
| 1,048,576 | 23.644 | 14.486 | 1,169.637 | 105 | 316 |
| 2,097,152 | 56.937 | 30.624 | 2,872.882 | 250 | 751 |

Medians of 10 repetitions after 3 warmups, commit `40b27eb` with no change in the measured code. Raw data:
[p10-5-gpu-crossover.jsonl](../validation/p10-5-gpu-crossover.jsonl). Table:
[p10-5-gpu-crossover.md](../validation/p10-5-gpu-crossover.md). Other programs used 0 to 13 % of the processors
([load](../validation/p10-5-gpu-crossover-load.txt)).

## Two findings

**The GPU time jumps at a second level of the recursion.** Up to about 1,000,000 keys, one union grid splits the
block into cells of at most 4,096 keys, the leaf capacity of the Intel UHD. The sort then takes 4 submissions. P09.7
and P10.2 measured it at 1,000,000 keys: 221 to 250 ms. At 1,048,576 keys, about a hundred cells exceed 4,096 keys.
Each of them is split again by a whole union grid into cells of a few dozen keys. The sort then takes 316 submissions
and 40,000 leaves, and its time rises from about 230 ms to 1,170 ms.

A probe at 1,000,000 and 1,048,575 keys reproduced the jump: 4 against 298 submissions, 251 against 1,054 ms. Its code
was not kept. Each extra submission costs about 3 ms, consistent with P10.2. The GPU cost depends on the shape of the
recursion more than on the bytes.

**A line in bytes misroutes small blocks.** `LinearCost::fit` through the medians of all sizes gives the GPU a fixed
cost of −70 ms and 169 ns per byte, because the two largest sizes dominate the fit. The lines cross at about 52,000
keys, and `crossover` reports that the GPU is cheaper below it. The measurements contradict this. `choose_route` with
these lines sends the blocks of 256 to 16,384 keys to the GPU, while the CPU is 20 to 300 times faster there. The
router and the measured winner agree in only 8 of 16 comparisons. On this laptop, the measured rule is simpler: always
sort on the CPU.

## Contract

`crossover(gpu, cpu)` returns where the GPU line is strictly below the CPU line, for sizes of zero bytes or more:
- `Never` when the lines are equal, when the GPU line is above, or when a cost is not finite;
- `Always`;
- `Above { bytes }` or `Below { bytes }`, at the crossing.

This is the cost rule of `choose_route` once the memory checks pass. `gpu_crossover` says whether a crossing lies
inside the measured sizes. A crossing outside them is an extrapolation.

## Checks

- `tests/crossover_contract.rs` (no GPU) covers:
  - each case of two lines: crossing above or below, everywhere, never, at zero bytes, non-finite costs, and the laptop
    costs;
  - 2,000 random pairs of lines at 8 sizes each, compared with `choose_route` itself. Sizes within a millionth of the
    crossing are skipped, and both routes occur more than 2,000 times.
- The tests kill 7 of 7 mutants of `crossover` ([raw output](../validation/p10-5-crossover-checks.txt)).
- `gpu_crossover` checks every GPU output against `reference_sort`, and `measure` checks the CPU outputs.

```sh
cargo run --release --locked -p ralps-bench --features gpu --bin gpu_crossover -- OUTPUT.jsonl
```

## Limits and follow-up

- One integrated GPU and one input (uniform u64). The other inputs of P09.7 are slower on the GPU.
- The router of P10.4 should not be given a single line fitted over sizes that span three orders of magnitude. Two
  better inputs would be a table of measured costs, or a model of the GPU in submissions and leaves.
- `device_sort` splits a cell that is slightly above the leaf capacity with a whole union grid. A sort of such cells
  in global memory, or a smaller grid for them, would remove the jump at 1,048,576 keys. P13.4 added the sort in
  global memory behind an option, and it removes the jump ([global leaves](36-gpu-global-leaves.md)).
- No CUDA and no discrete GPU.
