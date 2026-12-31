648 cells from docs/validation/p13-6-raw.jsonl
half width of the 95 % interval of the median, relative to the median: median 0.0660, largest 2.2210
speedup over std, by key type and sorter: faster / slower / undecided
  f64 parallel-1    0 / 13 / 14
  f64 parallel-12  10 /  4 / 13
  f64 parallel-2    0 / 11 / 16
  f64 parallel-4    9 /  5 / 13
  f64 parallel-8   10 /  4 / 13
  f64 rayon-1       0 / 20 /  7
  f64 rayon-12     19 /  3 /  5
  f64 rayon-2      19 /  4 /  4
  f64 rayon-4      19 /  4 /  4
  f64 rayon-8      19 /  4 /  4
  f64 sequential    0 / 13 / 14
  u64 parallel-1    0 / 14 / 13
  u64 parallel-12   6 /  6 / 15
  u64 parallel-2    0 / 14 / 13
  u64 parallel-4    1 /  7 / 19
  u64 parallel-8    6 /  6 / 15
  u64 rayon-1       0 / 26 /  1
  u64 rayon-12     17 /  9 /  1
  u64 rayon-2      10 / 10 /  7
  u64 rayon-4      17 /  9 /  1
  u64 rayon-8      17 / 10 /  0
  u64 sequential    0 / 14 / 13
speedup over Rayon with as many workers: faster / slower / undecided
  f64 parallel-1   11 / 13 /  3
  f64 parallel-12   6 / 20 /  1
  f64 parallel-2    4 / 20 /  3
  f64 parallel-4    7 / 20 /  0
  f64 parallel-8    7 / 20 /  0
  u64 parallel-1   13 / 14 /  0
  u64 parallel-12   7 / 19 /  1
  u64 parallel-2    4 / 16 /  7
  u64 parallel-4    7 / 19 /  1
  u64 parallel-8    8 / 19 /  0
0 problems
