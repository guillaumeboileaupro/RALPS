# Add equality buckets to the samplesort (P15.1)

## Result

The samplesort of P14 now gives a frequent key a bucket of its own. On duplicate keys at 10,000,000 keys, P14.3
found it at 0.33 to 0.38 of Rayon: it kept splitting and sorting blocks whose keys were equal. Since `ad26a52`, a
splitter that occurs twice or more among the 255 of a split has an equality bucket. The keys equal to it go there,
and that bucket is neither sorted nor split again.

- The output is still that of `reference_sort`, bit for bit. All 38,016 cells of the correctness matrix pass, with
  the GPU, at `ad26a52` with no change to the sort code after the commit. That includes the 15,840 samplesort cells
  (raw file: [p15-1-correctness-matrix.jsonl.gz](../validation/p15-1-correctness-matrix.jsonl.gz),
  [table](../validation/p15-1-correctness-matrix.md)).
- The tests check the order of the output buckets, the bound of 256 buckets, and frequent keys of `u64` and `f64`,
  with NaN payloads of both signs and both zeros. 8 of 8 mutants of the equality buckets are killed
  ([checks](../validation/p15-1-equality-checks.txt)).
- This task does not measure time. P15.3 measures whether the equality buckets close the gap with Rayon on
  repeated keys, and whether the extra comparison costs anything on spread keys.

## The equality buckets

A split still sorts a regular sample of 4,096 keys and keeps every 16th one as a splitter: 255 splitters. Then:

1. The distinct splitters are kept in order, each with the number of times it occurs. They are padded with the
   largest one up to 255 places, and form the implicit tree of 8 levels, as before. The tree gives the number `j`
   of padded distinct splitters below a key. So a key above distinct splitter `j - 1` and at most distinct
   splitter `j` is in tree bucket `j`, and a key above all of them is in tree bucket 255.
2. A splitter that occurs at least twice among the 255 is frequent: it takes at least 2 of the 255 places of the
   sample, about 1 key in 128 of the block or more. Its keys get an equality bucket right after the bucket of
   `j`. Output buckets are numbered in key order: the bucket of distinct splitter 0, its equality bucket if it
   has one, the bucket of distinct splitter 1, and so on, then the bucket above the largest splitter.
   A splitter that occurs `c` times takes `c` of the 255 places. With `u` distinct splitters and `e` equality
   buckets, `u + e ≤ 255`, so there are at most 256 output buckets and a bucket still fits in one byte.
3. After the descent of the tree, one more comparison, of the key with distinct splitter `j`, chooses between two
   tables: the output bucket of the keys equal to that splitter, and that of the others. With no frequent
   splitter, both tables are the identity and the buckets are those of P14.1.
4. After the scatter, an equality bucket is copied back without a sort. Every other bucket is sorted by
   `reference_sort`, or split again, as before.

Equal keys have the same bits in the total order of `SortKey`, so a bucket of equal keys is in order. `-0.0` and
`0.0` are distinct keys, and so are NaNs with different payloads: each gets its own equality bucket when it is
frequent.

`SampleStats` has a new field, `equal_buckets`: the number of nonempty equality buckets. Each of them is also
counted in `leaves`. A block whose 255 splitters are all equal is still sorted by `reference_sort` without a split,
as in P14.1.

## Checks

- `samplesort.rs` (unit tests): the output buckets follow the key order. Only the frequent splitters get an equality
  bucket, and the keys just below and above a frequent key are in other buckets. When every splitter occurs twice,
  there are 127 equality buckets, in order, and the last bucket is the 256th. Distinct splitters give the buckets
  of P14.1.
- `tests/samplesort.rs`: on uniform keys there is no equality bucket. When one key in three is 0, 0 gets one
  equality bucket. Two distinct keys give two equality buckets, and no other bucket has keys. Zipf keys get at
  least two. Five frequent floats (two NaN payloads, `-0.0`, `0.0` and 1.5) get five equality buckets with 1 and 3
  workers. Every distribution keeps the bits of `reference_sort` with 1, 2, 4 and 7 workers.
- The tests of the bench that run the samplesort pass: every type, distribution and order at 66,313 keys, and the
  timed sorter of P14.3.

```sh
cargo test --locked --release -p ralps-cpu --lib --test samplesort
cargo run --release --locked -p ralps-bench --features gpu --bin correctness_matrix -- \
  --samplesort docs/validation/p15-1-correctness-matrix.jsonl && gzip -9 docs/validation/p15-1-correctness-matrix.jsonl
```

## Limits

- No timing: P15.3 measures it.
- The matrix does not record the equality buckets, so it shows neither how many cells have one nor that they run.
  Only the tests count them.
- A key is frequent only if the regular sample sees it at two splitter places. A key just under 1 in 128 of the
  block may or may not be frequent, depending on where the sample falls.
- The extra comparison runs on every key, even when the split has no equality bucket.
