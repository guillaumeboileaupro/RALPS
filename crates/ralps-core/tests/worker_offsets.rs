//! Checks the ranges reserved for each worker against R06 and Lemma 3 of METHOD.md.

use std::ops::Range;

use ralps_core::ContractViolation::{ArithmeticOverflow, CountMismatch};
use ralps_core::{
    reference_sort, BinOffsets, BlockGrid, Bounds, Histogram, SortKey, SortParameters,
    WorkerOffsets,
};

/// Apply start(t,j) = sum of the counts before bin j + sum_{s<t} h_sj literally.
fn expected_range(counts: &[Vec<u64>], worker: usize, bin: usize) -> Range<usize> {
    let before_bin: u64 = counts.iter().flat_map(|row| &row[..bin]).sum();
    let earlier_workers: u64 = counts[..worker].iter().map(|row| row[bin]).sum();
    let start = (before_bin + earlier_workers) as usize;
    start..start + counts[worker][bin] as usize
}

/// Check the ranges against the definition, and that each position has exactly one owner, in the
/// order bin, then worker.
fn check_reservation(counts: &[Vec<u64>]) -> WorkerOffsets {
    let bins = counts.first().map_or(0, Vec::len);
    let lengths: Vec<usize> = counts
        .iter()
        .map(|row| row.iter().sum::<u64>() as usize)
        .collect();
    let total = lengths.iter().sum();
    let offsets = WorkerOffsets::new(bins, counts, &lengths).unwrap();
    assert_eq!(
        (offsets.worker_count(), offsets.bin_count()),
        (counts.len(), bins)
    );
    let mut owners = vec![None; total];
    for (worker, row) in counts.iter().enumerate() {
        for bin in 0..row.len() {
            let range = offsets.range(worker, bin).unwrap();
            assert_eq!(range, expected_range(counts, worker, bin));
            for position in range {
                assert_eq!(owners[position].replace((bin, worker)), None, "overlap");
            }
        }
        assert_eq!(offsets.range(worker, bins), None);
    }
    assert_eq!(offsets.range(counts.len(), 0), None);
    assert_eq!(offsets.range(usize::MAX, 0), None);
    assert!(owners.iter().all(Option::is_some), "uncovered position");
    assert!(
        owners.is_sorted(),
        "ranges must follow bin, then worker order"
    );
    for bin in 0..bins {
        let first = offsets.range(0, bin).unwrap().start;
        let last = offsets.range(counts.len() - 1, bin).unwrap().end;
        assert_eq!(offsets.bins().range(bin), Some(first..last));
    }
    offsets
}

#[test]
fn worked_example_has_the_documented_ranges() {
    // Example D of docs/research/11-worked-examples.md.
    let offsets = check_reservation(&[vec![2, 1, 3], vec![1, 4, 1]]);
    assert_eq!(offsets.bins().positions(), [0, 3, 8, 12]);
    let ranges: Vec<_> = (0..2)
        .map(|worker| {
            (0..3)
                .map(|bin| offsets.range(worker, bin).unwrap())
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(ranges, [[0..2, 3..4, 8..11], [2..3, 4..8, 11..12]]);
}

#[test]
fn every_small_count_matrix_is_an_exact_cover() {
    const WORKERS: usize = 3;
    const BINS: usize = 3;
    const VALUES: u64 = 3;
    for code in 0..VALUES.pow((WORKERS * BINS) as u32) {
        let digit = |cell: usize| code / VALUES.pow(cell as u32) % VALUES;
        let counts: Vec<Vec<u64>> = (0..WORKERS)
            .map(|worker| (0..BINS).map(|bin| digit(worker * BINS + bin)).collect())
            .collect();
        check_reservation(&counts);
    }
}

#[test]
fn uneven_chunks_empty_and_hot_bins_are_reserved() {
    // Bin 1 is empty, bin 2 is hot, worker 1 has no keys and worker 4 has only one bin.
    let offsets = check_reservation(&[
        vec![1, 0, 5, 0],
        vec![0, 0, 0, 0],
        vec![0, 0, 1, 0],
        vec![1, 0, 1, 1],
        vec![0, 0, 9, 0],
    ]);
    assert_eq!(offsets.bins().positions(), [0, 2, 2, 18, 19]);
    assert_eq!(offsets.range(1, 2), Some(7..7));
    assert_eq!(offsets.range(4, 2), Some(9..18));
}

#[test]
fn degenerate_shapes_reserve_nothing() {
    let none: [Vec<u64>; 0] = [];
    let offsets = WorkerOffsets::new(3, &none, &[]).unwrap();
    assert_eq!((offsets.worker_count(), offsets.bin_count()), (0, 3));
    assert_eq!(offsets.bins().positions(), [0, 0, 0, 0]);
    assert_eq!(offsets.range(0, 0), None);

    let offsets = WorkerOffsets::new(0, &[[0_u64; 0]; 2], &[0, 0]).unwrap();
    assert_eq!((offsets.worker_count(), offsets.bin_count()), (2, 0));
    assert_eq!(offsets.range(0, 0), None);
    assert_eq!(
        WorkerOffsets::new(0, &[[0_u64; 0]], &[1]),
        Err(CountMismatch)
    );
    check_reservation(&[vec![0, 0]]);
    assert_eq!(offsets.range(usize::MAX, usize::MAX), None);
}

#[test]
fn counts_that_do_not_match_the_chunks_are_rejected() {
    let counts = [vec![2_u64, 1], vec![0, 3]];
    assert_eq!(WorkerOffsets::new(2, &counts, &[3]), Err(CountMismatch));
    assert_eq!(
        WorkerOffsets::new(2, &counts, &[3, 3, 0]),
        Err(CountMismatch)
    );
    assert_eq!(WorkerOffsets::new(2, &counts, &[2, 4]), Err(CountMismatch));
    assert_eq!(WorkerOffsets::new(2, &counts, &[3, 2]), Err(CountMismatch));
    assert_eq!(WorkerOffsets::new(3, &counts, &[3, 3]), Err(CountMismatch));
    assert_eq!(WorkerOffsets::new(1, &counts, &[3, 3]), Err(CountMismatch));
    // Moving a key between bins keeps the row sums, so it can only be detected by the scatter.
    let moved = [vec![3_u64, 0], vec![0, 3]];
    assert_eq!(
        WorkerOffsets::new(2, &moved, &[3, 3]).unwrap().range(0, 0),
        Some(0..3)
    );
}

#[test]
fn overflow_is_rejected_and_never_wraps() {
    let largest = usize::MAX as u64;
    // A wrapped row sum would be 1, which is the chunk length.
    assert_eq!(
        WorkerOffsets::new(2, &[[largest, 2]], &[1]),
        Err(ArithmeticOverflow)
    );
    let rows = [[largest - 1, 0], [0, 1]];
    let offsets = WorkerOffsets::new(2, &rows, &[usize::MAX - 1, 1]).unwrap();
    assert_eq!(offsets.range(1, 1), Some(usize::MAX - 1..usize::MAX));
    // Each chunk is valid, but the block has more keys than `usize` can count.
    let rows = [[largest, 0], [0, 1]];
    assert_eq!(
        WorkerOffsets::new(2, &rows, &[usize::MAX, 1]),
        Err(ArithmeticOverflow)
    );
    let rows = [[largest, 0], [largest, 0]];
    let lengths = [usize::MAX, usize::MAX];
    assert_eq!(
        WorkerOffsets::new(2, &rows, &lengths),
        Err(ArithmeticOverflow)
    );
}

#[test]
fn chunk_ranges_hold_their_keys_in_a_stable_sort() {
    fn check<K: SortKey>(keys: &[K], chunk_keys: usize) {
        let bounds = Bounds::of(keys);
        for grid_intervals in [2, 3, 8, 100] {
            let parameters = SortParameters {
                grid_intervals,
                ..SortParameters::default()
            };
            let grid = BlockGrid::union(&bounds, &parameters.validate().unwrap());
            let chunks: Vec<&[K]> = keys.chunks(chunk_keys).collect();
            let rows: Vec<Histogram> = chunks
                .iter()
                .map(|chunk| Histogram::count(&grid, chunk).unwrap())
                .collect();
            let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
            let offsets = WorkerOffsets::new(grid.cell_count(), &rows, &lengths).unwrap();
            let all = Histogram::count(&grid, keys).unwrap();
            assert_eq!(offsets.bins().positions().last(), Some(&keys.len()));
            assert_eq!(
                offsets.bins(),
                &BinOffsets::new(all.counts(), keys.len()).unwrap()
            );
            // A stable sort by cell keeps the chunk order inside each cell, which is the order of
            // the worker ranges.
            let mut tagged: Vec<(usize, usize, K)> = Vec::new();
            for (worker, chunk) in chunks.iter().enumerate() {
                tagged.extend(
                    chunk
                        .iter()
                        .map(|&key| (grid.cell_of(key).unwrap(), worker, key)),
                );
            }
            tagged.sort_by_key(|&(cell, _, _)| cell);
            for (worker, chunk) in chunks.iter().enumerate() {
                for cell in 0..grid.cell_count() {
                    let range = offsets.range(worker, cell).unwrap();
                    let in_cell = chunk.iter().filter(|&&key| grid.cell_of(key) == Ok(cell));
                    assert_eq!(range.len(), in_cell.count());
                    assert!(tagged[range]
                        .iter()
                        .all(|&(c, w, _)| (c, w) == (cell, worker)));
                }
            }
            let mut sorted = keys.to_vec();
            reference_sort(&mut sorted);
            let cells: Vec<usize> = sorted
                .iter()
                .map(|&key| grid.cell_of(key).unwrap())
                .collect();
            assert!(cells
                .iter()
                .zip(&tagged)
                .all(|(&cell, &(c, _, _))| cell == c));
        }
    }
    let mixed: Vec<i64> = (0..997_i64).map(|i| (i * 7_919) % 2_003 - 1_000).collect();
    for chunk_keys in [1, 3, 100, 997, 2_000] {
        check(&mixed, chunk_keys);
    }
    check::<u32>(&[], 4);
    check(&[5_u64; 10], 3);
    check(
        &[
            f32::NAN,
            1.5,
            -0.0,
            f32::NEG_INFINITY,
            0.0,
            -2.5,
            -f32::NAN,
            1.0,
        ],
        3,
    );
}
