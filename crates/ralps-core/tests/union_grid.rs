//! Checks the boundaries of one region against R05 and the contract of METHOD.md, Section 4.

use std::collections::BTreeSet;

use ralps_core::{
    geometric_candidates, linear_candidates, Bounds, Region, RegionGrid, SortConfig, SortKey,
    SortParameters,
};

fn config(grid_intervals: usize) -> SortConfig {
    let parameters = SortParameters {
        grid_intervals,
        small_node_keys: grid_intervals,
        chunk_keys: grid_intervals,
        max_depth: 1,
    };
    parameters.validate().unwrap()
}

fn bits<K: SortKey>(keys: &[K]) -> Vec<K::Bits> {
    keys.iter().map(|key| key.key_bits()).collect()
}

/// Build a grid for the region of `low` and return its interior boundaries.
fn interior<K: SortKey>(low: K, high: K, candidates: &[K]) -> Vec<K::Bits> {
    let bounds = Bounds::of(&[high, low]);
    let grid = RegionGrid::from_candidates(&bounds, low.region(), candidates.to_vec()).unwrap();
    assert_eq!(
        bits(&[grid.range().min(), grid.range().max()]),
        bits(&[low, high])
    );
    assert_eq!(grid.cell_count(), grid.interior().len() + 1);
    bits(grid.interior())
}

#[test]
fn worked_example_matches_the_documented_union() {
    let bounds = Bounds::of(&[1_000_u64, 1]);
    let grid = RegionGrid::union(&bounds, Region::Positive, &config(3)).unwrap();
    assert_eq!(grid.interior(), [10, 100, 334, 667]);
    // The example reaches the limit of 2B - 1 cells.
    assert_eq!(grid.cell_count(), config(3).max_region_cells());

    let bounds = Bounds::of(&[-1_000_i32, -1]);
    let grid = RegionGrid::union(&bounds, Region::Negative, &config(3)).unwrap();
    assert_eq!(grid.interior(), [-667, -334, -100, -10]);
}

#[test]
fn every_small_candidate_sequence_is_clipped_sorted_and_deduplicated() {
    // Candidates 0 to 6 surround the bounds 1 and 5. Every sequence of four includes every order,
    // repetition, endpoint and outside key.
    for code in 0..7_u32.pow(4) {
        let candidates: Vec<u32> = (0..4).map(|digit| code / 7_u32.pow(digit) % 7).collect();
        let expected: BTreeSet<u32> = candidates
            .iter()
            .copied()
            .filter(|key| (2..=4).contains(key))
            .collect();
        assert!(interior(1, 5, &candidates)
            .into_iter()
            .eq(expected.iter().copied()));

        // The same positions shifted into the negative region, in the same key order.
        let shifted: Vec<i64> = candidates.iter().map(|&key| i64::from(key) - 10).collect();
        let expected = expected.iter().map(|&key| (i64::from(key) - 10) as u64);
        assert!(interior(-9_i64, -5, &shifted).into_iter().eq(expected));
    }
}

#[test]
fn union_contains_exactly_the_interior_candidates_of_both_grids() {
    fn check(low: u64, high: u64, intervals: usize) {
        let bounds = Bounds::of(&[low, high]);
        let config = config(intervals);
        let expected: BTreeSet<u64> = linear_candidates(&bounds, Region::Positive, &config)
            .into_iter()
            .chain(geometric_candidates(&bounds, Region::Positive, &config))
            .filter(|&key| low < key && key < high)
            .collect();
        let grid = RegionGrid::union(&bounds, Region::Positive, &config).unwrap();
        assert!(grid.interior().iter().eq(&expected));
        assert!(grid.cell_count() <= config.max_region_cells());
    }
    for low in 1..12 {
        for high in low..30 {
            for intervals in [2, 3, 8, 40] {
                check(low, high, intervals);
            }
        }
    }
    for high in [1 << 20, 1 << 63, u64::MAX - 1, u64::MAX] {
        for intervals in [2, 256, 1_000] {
            check(1, high, intervals);
            check(high - 10, high, intervals);
        }
    }
}

#[test]
fn float_candidates_outside_the_region_are_discarded() {
    let outside = [
        f64::NAN,
        -f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
        -2.0,
        1.0,
        4.0,
        1.0_f64.next_down(),
        4.0_f64.next_up(),
    ];
    assert_eq!(interior(1.0, 4.0, &outside), []);
    let inside = [4.0_f64.next_down(), 2.0, 1.0_f64.next_up(), 2.0];
    let expected = bits(&[1.0_f64.next_up(), 2.0, 4.0_f64.next_down()]);
    assert_eq!(
        interior(1.0, 4.0, &[inside.as_slice(), &outside].concat()),
        expected
    );
}

#[test]
fn nan_boundaries_use_the_total_order() {
    // Float comparisons are false for NaN, so only the total order can clip and deduplicate these.
    let nan = |payload: u32| f32::from_bits(0x7fc0_0000 | payload);
    let candidates = [
        nan(3),
        nan(2),
        nan(3),
        nan(1),
        nan(5),
        nan(9),
        1.0,
        f32::INFINITY,
    ];
    assert_eq!(
        interior(nan(1), nan(5), &candidates),
        bits(&[nan(2), nan(3)])
    );
}

#[test]
fn regions_without_an_interior_key_have_one_cell() {
    let keys = [-0.0_f64, 0.0, 7.0, 7.0, f64::INFINITY, f64::NAN];
    let bounds = Bounds::of(&keys);
    for region in Region::ALL {
        let grid = RegionGrid::union(&bounds, region, &config(8));
        let is_present = bounds.region(region).is_some();
        assert_eq!(
            grid.map(|grid| grid.cell_count()),
            is_present.then_some(1),
            "{region:?}"
        );
    }
    // Consecutive keys leave no room for a boundary.
    let bounds = Bounds::of(&[8_u64, 9]);
    let grid = RegionGrid::union(&bounds, Region::Positive, &config(8)).unwrap();
    assert_eq!(grid.cell_count(), 1);
    let bounds = Bounds::of(&[1.0_f64, 1.0_f64.next_up()]);
    let grid = RegionGrid::union(&bounds, Region::Positive, &config(8)).unwrap();
    assert_eq!(grid.cell_count(), 1);
}
