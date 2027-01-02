1309 cells from docs/validation/p14-3-raw.jsonl
half width of the 95 % interval of the median, relative to the median: median 0.0892, largest 1.2561
speedup over std, by key type and sorter: faster / slower / undecided
  f64 parallel-1    2 / 24 / 12
  f64 parallel-12  19 /  6 / 13
  f64 parallel-2    1 / 20 / 17
  f64 parallel-4   12 / 11 / 15
  f64 parallel-8   18 /  7 / 13
  f64 rayon-1       0 / 29 /  9
  f64 rayon-12     27 /  6 /  5
  f64 rayon-2      27 /  5 /  6
  f64 rayon-4      28 /  6 /  4
  f64 rayon-8      28 /  6 /  4
  f64 samplesort-1  0 / 23 / 15
  f64 samplesort-12 23 /  2 / 13
  f64 samplesort-2 16 /  3 / 19
  f64 samplesort-4 24 /  2 / 12
  f64 samplesort-8 22 /  3 / 13
  f64 sequential    0 / 23 / 15
  u64 parallel-1    0 / 26 / 13
  u64 parallel-12  12 /  9 / 18
  u64 parallel-2    0 / 24 / 15
  u64 parallel-4    5 / 12 / 22
  u64 parallel-8   13 / 10 / 16
  u64 rayon-1       1 / 29 /  9
  u64 rayon-12     26 /  5 /  8
  u64 rayon-2      14 /  7 / 18
  u64 rayon-4      25 /  5 /  9
  u64 rayon-8      25 /  7 /  7
  u64 samplesort-1  0 / 25 / 14
  u64 samplesort-12 17 /  3 / 19
  u64 samplesort-2 10 / 11 / 18
  u64 samplesort-4 16 /  4 / 19
  u64 samplesort-8 17 /  3 / 19
  u64 sequential    0 / 26 / 13
speedup over Rayon with as many workers: faster / slower / undecided
  f64 parallel-1   13 / 25 /  0
  f64 parallel-12   9 / 28 /  1
  f64 parallel-2    4 / 28 /  6
  f64 parallel-4    9 / 28 /  1
  f64 parallel-8   10 / 28 /  0
  f64 samplesort-1 12 / 18 /  8
  f64 samplesort-12 10 / 15 / 13
  f64 samplesort-2  5 / 20 / 13
  f64 samplesort-4  9 / 17 / 12
  f64 samplesort-8  9 / 13 / 16
  u64 parallel-1   10 / 25 /  4
  u64 parallel-12   6 / 28 /  5
  u64 parallel-2    5 / 23 / 11
  u64 parallel-4    4 / 29 /  6
  u64 parallel-8   10 / 27 /  2
  u64 samplesort-1 19 / 12 /  8
  u64 samplesort-12  9 / 16 / 14
  u64 samplesort-2  6 / 12 / 21
  u64 samplesort-4  6 / 13 / 20
  u64 samplesort-8 10 / 13 / 16
0 problems
