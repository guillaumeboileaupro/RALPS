# Add a parallel samplesort (P14.1)

## Result

`samplesort` of `ralps-cpu` sorts a slice by sampled splitters instead of the union grid. Its output is the
output of `reference_sort`, bit for bit, for every number of workers. The recursion of RALPS (`sort_block`) is
unchanged, so both sorters run from one commit. P14.1 adds the method and its checks only. P14.2 runs it on the
correctness matrix, and P14.3 measures it against `std` and Rayon with intervals. This note gives no speedup.

## Method

```rust
pub fn samplesort<K: SortKey>(
    pool: &CpuPool,
    keys: &mut [K],
    settings: &BlockSettings,
) -> Result<SampleStats, ContractViolation>
```

1. A block of at most `standard_max_keys` keys is sorted by `reference_sort` (P13.2). With `detect_presorted`, an
   ordered block is one leaf: reversed, or left in place (P13.1). Both are read from `settings`, as in
   `sort_block`.
2. A block of at most `SAMPLE_MIN_KEYS` (32,768) keys, a block at the depth bound `config.max_depth()`, and a block
   whose scratch array is refused by `budget` or by the allocator, are sorted by `reference_sort`.
3. A split takes 4,096 keys at a regular stride, sorts them and keeps every 16th one: 255 splitters. They form an
   implicit tree of 8 levels, and a key reaches its bucket in 8 comparisons of `total_order`, with no branch that
   depends on the key. Bucket `b` holds the keys above splitter `b - 1` and at most splitter `b`. When the first and
   last splitters are equal, the block is sorted by `reference_sort` instead.
4. The block is cut into chunks of at least `SAMPLE_MIN_KEYS` keys, at most 4 per worker. Each chunk keeps the
   bucket of each key in one byte, and counts its keys per bucket in a private histogram.
5. `WorkerOffsets` gives each chunk and bucket its range of the scratch array. The scratch array is cut into these
   exclusive slices, as in `scatter_chunks`, and each chunk copies its keys into its own slices. The compiler proves
   that the writes are disjoint, and the crate has no `unsafe` code.
6. Each bucket is sorted by `reference_sort`, or split again with its home range as scratch when it holds more than
   4 times its share and more than `SAMPLE_MIN_KEYS` keys. It is then copied back. The buckets run in parallel.

The splitters of every split include two different keys, so every split has at least two nonempty buckets and the
recursion ends. The depth bound ends it in any case. `SampleStats` counts the splits and the leaves.

## Memory

One scratch array of the length of the input, which `budget` must admit, and one byte per key for the buckets of a
split, which it does not count. The recursion on a bucket uses the home range of the bucket as scratch and
allocates no other array of keys.

## Checks

`crates/ralps-cpu/tests/samplesort.rs` compares the bits with `reference_sort` on (the distributions with 1, 2, 4 and 7 workers, the others with 1 to 3):

- uniform keys, 1,000 distinct keys, 2 distinct keys, keys of which one in three is 0, powers of two (a Zipf-like
  law), sorted, reverse and constant keys;
- periodic keys whose regular sample sees only one key: no split;
- keys whose sample is spread while the others are between two adjacent splitters: the first split puts them in one
  bucket, which is split again (2 splits);
- `f64` with quiet and signaling NaNs of both signs and with payloads, signed zeros, infinities, subnormals and the
  extreme finite values, and `i64` and `f32` keys;
- 0, 1, 2, 1,000 and 32,768 keys, and a depth bound of 0: one leaf;
- the standard threshold, the presortedness check on ascending and descending keys, and a budget one byte below and
  at the size of the scratch array.

Two unit tests check the bucket of every key against the splitters below it, and that equal splitters give no tree.
Mutation testing: 11 of 11 mutants killed ([checks](../validation/p14-1-samplesort-checks.txt)).

```sh
cargo test --release --locked -p ralps-cpu --lib --test samplesort
```

## Limits

- The sample is taken at a regular stride, so a periodic input can hide its keys from it. Such an input is
  sorted by `reference_sort`, or split again, and stays correct. Its time is not bounded better than that of
  `reference_sort`.
- No bucket holds only the keys equal to one splitter. Many repeated keys therefore go through a split and a
  standard sort of their bucket.
- The bucket bytes are not in the memory budget.
- No timing is reported here. P14.3 measures it.
