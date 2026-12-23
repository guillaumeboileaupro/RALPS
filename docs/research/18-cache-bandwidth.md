# Cache, NUMA and memory bandwidth

Where the caches and the memory bandwidth limit the passes of a split (P08.5). The program `cache_profile` times the
passes of one split of uniform u64 keys for blocks from 8 KiB to 128 MiB, on one thread, and then for the largest block
with 1 to 12 threads. The sort code did not change.

## Result

1. **On one thread, the count and the scatter do not depend on the caches.** They take 9 to 11 ns and 10 to 12.5 ns per
   key from 32 KiB to 128 MiB, while a copy goes from 0.14 to 1.0 ns per key. They are limited by the search of the cells,
   not by the memory.
2. **The memory bandwidth limits a copy at about 16 GB/s.** A copy of keys beyond the last cache moves 16 bytes per key
   in 1.0 ns on one thread, and is not faster with more threads. A read reaches 17 to 18 GB/s with 4 or more threads.
3. **With 12 threads, the scatter is about half as fast as a copy.** It takes 2.25 ns per key, against 1.20 ns for a
   copy. The count scales 6.6 times and the scatter 5.4 times on 6 cores. More speed on 12 threads would soon meet the
   memory bandwidth, while one thread is far from it.
4. **NUMA could not be measured.** This laptop has one memory node.

## One thread

Median nanoseconds per key, for one pass over the keys:

| Keys | Size | Read | Copy | Count | Scatter | std sort |
|---:|---:|---:|---:|---:|---:|---:|
| 1,024 | 8 KiB | 0.12 | 0.08 | 14.75 | 16.61 | 6.33 |
| 4,096 | 32 KiB | 0.13 | 0.14 | 10.01 | 12.08 | 8.05 |
| 16,384 | 128 KiB | 0.16 | 0.19 | 9.06 | 10.75 | 10.72 |
| 65,536 | 512 KiB | 0.19 | 0.24 | 10.27 | 12.42 | 13.05 |
| 262,144 | 2 MiB | 0.20 | 0.43 | 8.91 | 10.32 | 13.77 |
| 1,048,576 | 8 MiB | 0.54 | 0.63 | 10.55 | 12.52 | 18.12 |
| 4,194,304 | 32 MiB | 0.54 | 1.01 | 10.76 | 12.18 | 21.00 |
| 16,777,216 | 128 MiB | 0.53 | 1.00 | 10.31 | 12.06 | 24.02 |

The caches of one core are 32 KiB of data and 256 KiB, and the last cache of 12 MiB is shared by all the cores. The read
and the copy slow down when the keys leave these caches. The count and the scatter stay between 9 and 12.5 ns per key
above 1,024 keys. At 1,024 keys, the fixed cost of a pass on the pool adds about 5 ns per key. The standard sort grows
with log n, as expected.

Each pass of each call is timed on its own, and the times of the calls are added. A timed region that does nothing
takes about 20 ns on this laptop, measured apart from the program. This adds about 0.02 ns per key at 1,024 keys and
less than 0.005 ns per key from 4,096 keys. The read and the copy of 1,024 keys, about 120 ns and 80 ns, are therefore
16 % to 24 % too long. The other times and the results above do not change.

## Threads

Median nanoseconds per key for 16,777,216 keys (128 MiB):

| Threads | Read | Copy | Count | Scatter | Count speedup | Scatter speedup |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0.53 | 1.00 | 10.31 | 12.06 | 1.0 | 1.0 |
| 2 | 0.48 | 1.13 | 5.42 | 6.42 | 1.9 | 1.9 |
| 4 | 0.45 | 1.16 | 2.80 | 3.41 | 3.7 | 3.5 |
| 6 | 0.45 | 1.18 | 1.97 | 2.53 | 5.2 | 4.8 |
| 12 | 0.46 | 1.20 | 1.57 | 2.25 | 6.6 | 5.4 |

A copy of 1.0 ns per key moves 8 bytes read and 8 bytes written, about 16 GB/s, without the reads that a cache can add
before a write. The scatter moves the same bytes, so at 2.25 ns per key it uses about 7 GB/s, half of what a copy reaches.
The read and copy with several threads include the start of their threads, which was not measured apart.

## Consequence for P08

- On one thread, the search of the cells is the limit, as P08.1 and P08.3 found. Vector instructions would help there,
  but they need `unsafe` code, which every crate forbids (P08.2).
- On 12 threads, the scatter is within a factor of two of the memory bandwidth, so a faster search would gain less there.
  Keeping the cells of the count for the scatter would add 2 to 4 bytes per key in both passes.
- A machine with several memory nodes is needed to measure NUMA.

## Method

- Program: `crates/ralps-bench/src/bin/cache_profile.rs` and `crates/ralps-bench/src/cache.rs`, compiled in release mode
  with Rust 1.98.0, at commit `50e8c25` with the P08.5 changes, which do not touch the sort. After the kept run, the
  target of the copy starts with the keys in reverse order, so that a copy that writes nothing is detected, and a type
  of the program got a name. The timed code did not change.
- Input: uniform u64 keys with seed 42, described with their SHA-256 in the raw file.
- Passes: read and add every key, copy the keys, count the chunks of 65,536 keys on the union grid with `count_chunks`,
  and scatter them into one bin per cell with `scatter_chunks`. The scatter is compared with the sequential one. Every
  output is written once before it is timed.
- Three warm-up rounds and 10 measured rounds. A round of a small block repeats the passes until at least 4,194,304 keys
  are processed. The interquartile range of a pass is at most 14% of its median, except at 262,144 keys, where it reaches
  55%.
- Other programs used 1.4% to 4.7% of the processors, within the limit of 25% of the earlier reports.
- Machine: Intel Core i7-10850H, 6 cores and 12 threads, 16 GB of memory, one memory node, Linux 6.8, governor
  `powersave`.

Raw results: [cache and bandwidth](../validation/p08-5-cache-bandwidth.jsonl). To run it again:

```text
cargo run --release --locked -p ralps-bench --bin cache_profile -- OUTPUT.jsonl
```

## Limits

- The system does not allow `perf`, so cache misses and the bytes that really moved were not measured. The bandwidths
  above count only the bytes of the keys.
- One machine, one memory node and u64 keys only. The frequency was not fixed. CUDA was not run.
