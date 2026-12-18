//! Checks the checked prefix sums against the scatter contract in Section 6 of METHOD.md (R06).

use ralps_core::ContractViolation::{ArithmeticOverflow, CountMismatch};
use ralps_core::{
    reference_sort, BinOffsets, BlockGrid, Bounds, Histogram, SortKey, SortParameters,
};

#[test]
fn worked_example_has_the_documented_offsets() {
    // Example D of docs/research/11-worked-examples.md.
    let offsets = BinOffsets::new(&[3, 5, 4], 12).unwrap();
    assert_eq!(offsets.positions(), [0, 3, 8, 12]);
    assert_eq!(offsets.range(0), Some(0..3));
    assert_eq!(offsets.range(1), Some(3..8));
    assert_eq!(offsets.range(2), Some(8..12));
    assert_eq!(offsets.range(3), None);
    assert_eq!(offsets.range(4), None);
    assert_eq!(offsets.range(usize::MAX), None);
}

#[test]
fn empty_bins_have_empty_ranges() {
    let offsets = BinOffsets::new(&[0, 2, 0, 0, 1, 0], 3).unwrap();
    assert_eq!(offsets.positions(), [0, 0, 2, 2, 2, 3, 3]);
    assert_eq!(offsets.range(2), Some(2..2));
    assert_eq!(offsets.range(5), Some(3..3));
    assert_eq!(BinOffsets::new(&[0, 0], 0).unwrap().positions(), [0, 0, 0]);
}

#[test]
fn no_bin_is_valid_only_without_keys() {
    let offsets = BinOffsets::new(&[], 0).unwrap();
    assert_eq!(offsets.positions(), [0]);
    assert_eq!(offsets.range(0), None);
    assert_eq!(BinOffsets::new(&[], 1), Err(CountMismatch));
}

#[test]
fn inconsistent_totals_are_rejected() {
    assert_eq!(BinOffsets::new(&[3, 5, 4], 11), Err(CountMismatch));
    assert_eq!(BinOffsets::new(&[3, 5, 4], 13), Err(CountMismatch));
    assert_eq!(BinOffsets::new(&[0], 1), Err(CountMismatch));
}

#[test]
fn overflow_is_rejected_and_never_wraps() {
    let largest = usize::MAX as u64;
    let offsets = BinOffsets::new(&[largest - 1, 1, 0], usize::MAX).unwrap();
    assert_eq!(offsets.range(1), Some(usize::MAX - 1..usize::MAX));
    assert_eq!(BinOffsets::new(&[largest, 1], 0), Err(ArithmeticOverflow));
    // A wrapped sum would be 5, which is the number of keys.
    assert_eq!(
        BinOffsets::new(&[largest, 1, 5], 5),
        Err(ArithmeticOverflow)
    );
}

#[test]
fn ranges_hold_the_keys_of_their_cell_in_the_sorted_block() {
    fn check<K: SortKey>(keys: &[K]) {
        let mut sorted = keys.to_vec();
        reference_sort(&mut sorted);
        let bounds = Bounds::of(keys);
        for grid_intervals in [2, 3, 8, 100] {
            let parameters = SortParameters {
                grid_intervals,
                ..SortParameters::default()
            };
            let grid = BlockGrid::union(&bounds, &parameters.validate().unwrap());
            let histogram = Histogram::count(&grid, keys).unwrap();
            let offsets = BinOffsets::new(histogram.counts(), keys.len()).unwrap();
            let mut covered = 0;
            for cell in 0..grid.cell_count() {
                let range = offsets.range(cell).unwrap();
                assert_eq!(range.start, covered);
                covered = range.end;
                for &key in &sorted[range] {
                    assert_eq!(grid.cell_of(key), Ok(cell));
                }
            }
            assert_eq!(covered, keys.len());
            assert_eq!(offsets.range(grid.cell_count()), None);
        }
    }
    check::<u32>(&[]);
    check(&[5_u64; 10]);
    check(&(-500..1_500_i32).rev().collect::<Vec<_>>());
    check(&[i64::MAX, -7, 0, 3, -1, 1 << 40, 0, 2, 1, i64::MIN]);
    check(&[
        f32::NAN,
        1.5,
        -0.0,
        f32::NEG_INFINITY,
        0.0,
        -2.5,
        -f32::NAN,
        1.0,
    ]);
    check(&[
        f64::INFINITY,
        f64::MAX,
        f64::MIN_POSITIVE,
        -1.0,
        f64::MIN,
        0.0,
    ]);
}
