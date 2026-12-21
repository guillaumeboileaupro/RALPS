# Worker scaling of the CPU recursion

First measurements of the parallel recursion (P07.6), on one laptop. They describe the code of commit `16207e3`
with uncalibrated coefficients. They are not the full benchmark matrix of P11.

## Result

- With 12 workers on 6 cores, the recursion is 4.9 to 5.9 times faster than with one worker, except on constant keys.
  With 6 workers, it is 3.6 to 4.9 times faster.
- On one thread, it is 4 to 7 times slower than the sort of the Rust standard library on the random inputs, and 90 to
  170 times slower on sorted keys, which the standard sort detects.
- As a result, 12 workers only reach about the time of the standard sort **on one thread**: 0.74 to 1.32 times its
  speed on the random inputs. Sorted keys stay 19 to 31 times slower.

The method is therefore not competitive yet. Scaling is acceptable, and the cost of the sequential work is the
problem. No parallel baseline was measured.

## Times

Median of 10 repetitions. "std" is the standard sort and "sequential" is the recursion without a pool. The other
columns use the pool with the given number of workers.

### 1,000,000 keys

| Input | std ms | sequential ms | 1 worker ms | 12 workers ms | std / 12 workers |
|---|---:|---:|---:|---:|---:|
| uniform | 35.8 | 147.6 | 149.6 | 27.2 | 1.32 |
| log-uniform | 29.9 | 139.9 | 149.0 | 26.6 | 1.13 |
| zipf | 23.6 | 158.4 | 156.9 | 31.9 | 0.74 |
| clusters | 28.4 | 144.7 | 148.9 | 29.0 | 0.98 |
| constant | 0.9 | 3.5 | 3.7 | 1.0 | 0.95 |
| sorted | 0.8 | 141.5 | 135.4 | 25.6 | 0.03 |

### 10,000,000 keys

| Input | std ms | sequential ms | 1 worker ms | 12 workers ms | std / 12 workers |
|---|---:|---:|---:|---:|---:|
| uniform | 453.1 | 2050.2 | 2075.3 | 391.3 | 1.16 |
| log-uniform | 437.3 | 1862.2 | 1870.1 | 355.1 | 1.23 |
| zipf | 234.8 | 1738.7 | 1774.9 | 298.9 | 0.79 |
| clusters | 248.9 | 1519.6 | 1523.1 | 263.2 | 0.95 |
| constant | 23.2 | 55.8 | 57.5 | 13.7 | 1.69 |
| sorted | 21.2 | 1972.1 | 1993.2 | 403.9 | 0.05 |

### Speedup over one worker

| Input | Keys | 2 | 4 | 6 | 8 | 12 |
|---|---:|---:|---:|---:|---:|---:|
| uniform | 1M | 1.93 | 3.14 | 4.11 | 4.58 | 5.50 |
| log-uniform | 1M | 1.96 | 3.47 | 4.17 | 4.68 | 5.60 |
| zipf | 1M | 1.78 | 2.87 | 3.61 | 4.39 | 4.92 |
| clusters | 1M | 1.92 | 3.08 | 3.86 | 4.54 | 5.14 |
| constant | 1M | 1.18 | 2.99 | 3.51 | 3.59 | 3.72 |
| sorted | 1M | 1.89 | 3.24 | 4.33 | 4.38 | 5.29 |
| uniform | 10M | 1.88 | 3.42 | 4.35 | 4.91 | 5.30 |
| log-uniform | 10M | 1.91 | 3.51 | 4.33 | 4.79 | 5.27 |
| zipf | 10M | 2.00 | 3.60 | 4.86 | 5.25 | 5.94 |
| clusters | 10M | 1.94 | 3.55 | 4.64 | 5.10 | 5.79 |
| constant | 10M | 1.63 | 2.78 | 3.30 | 3.65 | 4.19 |
| sorted | 10M | 1.86 | 3.38 | 4.10 | 4.47 | 4.93 |

The processor has 6 cores with two threads each. Above 6 workers, the workers share cores, so a speedup of 12 is not
possible.

## Where the time goes

Median times of the passes of the first split, on one thread and for 10,000,000 keys:

| Input | Whole split ms | Bounds ms | Count ms | Counting passes | Scatter ms |
|---|---:|---:|---:|---:|---:|
| uniform | 616.8 | 45.4 | 187.7 | 1 | 384.1 |
| log-uniform | 666.7 | 52.8 | 201.1 | 1 | 400.6 |
| zipf | 880.9 | 39.0 | 493.9 | 3 | 344.9 |
| clusters | 1066.8 | 49.9 | 557.8 | 3 | 450.3 |
| sorted | 507.8 | 29.1 | 158.6 | 1 | 317.1 |

- The first split alone costs more than the whole standard sort, for every input that is split.
- Counting and scattering take most of the split. Both search the cell of each key by bisection, and the scatter then
  also searches the bin of the cell. This repeated search is a likely cause, but the search and the memory accesses
  were not timed separately here. The [profile on one thread](15-scalar-profile.md) does it.
- The fallback grids of zipf and clusters add two counting passes.
- The recursion splits too far. With 10,000,000 uniform keys, it makes 1,686 splits and 78,771 leaves of 127 keys on
  average, although nodes of up to 4,096 keys need no split. The uncalibrated score is a likely cause.

P08 should first avoid the second search and speed up the first one, then P08 or a calibration task should reduce the
number of small leaves. Each change must be measured again.

## Method

- Program: `crates/ralps-bench/src/bin/worker_scaling.rs`, compiled in release mode with Rust 1.98.0.
- Keys: u64 with seed 42. The raw files describe each input and its SHA-256.
- Every number of workers uses the same settings, with a target load for 12 workers and 4 parts per worker. The
  recursion is then the same, and only its schedule changes. A user of one worker would choose other settings.
- Three warm-up rounds and 10 measured rounds. Each round runs every sorter once in a random order with a fixed seed.
- The time includes the allocation of the scratch. It excludes the copy of the input, the start of the pool and the
  check of the output. Every output has the bits of the reference output, which the oracle checks.
- Machine: Intel Core i7-10850H, 6 cores and 12 threads, 16 GB of memory, Linux 6.8, governor `powersave`.

Raw results: [1,000,000 keys](../validation/p07-6-scaling-1m.jsonl) and
[10,000,000 keys](../validation/p07-6-scaling-10m.jsonl). To run it again:

```text
cargo run --release --locked -p ralps-bench --bin worker_scaling -- OUTPUT.jsonl 1000000
```

## Limits

- The laptop was in use. A run was kept only if other programs used less than 15% of the processors for every input.
  They used 7% to 14%. This rule was fixed before the kept runs. One earlier run was stopped and rejected, because a
  compilation of another project used the machine.
- The interquartile range is up to 30% of the median for the standard sort with 1,000,000 keys, and larger on constant
  keys. Small differences between two sorters mean nothing.
- The laptop was suspended during the second run. The last repetition of one worker on 10,000,000 sorted keys took
  5.5 s instead of 2.0 s, probably for this reason. It is kept in the raw file and does not change the median much.
- The raw files report a change of `Cargo.lock`. It only adds `ralps-cpu` to the dependencies of `ralps-bench`.
- The frequency of the processor was not fixed, and it falls when more cores work. Cache misses, bandwidth and peak
  memory were not measured. Only u64 keys and one machine were tested. CUDA was not run.
