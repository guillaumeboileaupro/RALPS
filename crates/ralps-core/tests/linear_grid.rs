//! Checks the linear boundary candidates of METHOD.md, Section 3, and the cell width of Lemma 7.

use ralps_core::{linear_candidates, Bounds, Region, SortConfig, SortKey, SortParameters};

fn config(grid_intervals: usize) -> SortConfig {
    let parameters = SortParameters {
        grid_intervals,
        small_node_keys: grid_intervals,
        chunk_keys: grid_intervals,
        max_depth: 1,
    };
    parameters.validate().unwrap()
}

fn candidates<K: SortKey>(keys: &[K], region: Region, intervals: usize) -> Vec<K> {
    linear_candidates(&Bounds::of(keys), region, &config(intervals))
}

/// Check the definition of the floor for each candidate magnitude, without dividing.
fn check_magnitudes(low: u64, high: u64, magnitudes: &[u64], intervals: usize) {
    assert_eq!(magnitudes.len(), intervals - 1);
    let intervals = intervals as u128;
    for (index, &magnitude) in (1_u128..).zip(magnitudes) {
        let offset = u128::from(magnitude.checked_sub(low).unwrap());
        let target = u128::from(high - low) * index;
        assert!(offset * intervals <= target && target < (offset + 1) * intervals);
    }
}

fn check_integers(low: u64, high: u64, intervals: usize) {
    let expected = candidates(&[high, low], Region::Positive, intervals);
    check_magnitudes(low, high, &expected, intervals);

    if let (Ok(low), Ok(high)) = (u32::try_from(low), u32::try_from(high)) {
        let keys = candidates(&[low, high], Region::Positive, intervals);
        assert_eq!(
            keys.iter().map(|&key| u64::from(key)).collect::<Vec<u64>>(),
            expected
        );
    }
    if high <= 1 << 63 {
        // The magnitude 2^63 exists only for negative keys.
        let negate = |magnitude: u64| (magnitude as i64).wrapping_neg();
        let keys = candidates(&[negate(low), negate(high)], Region::Negative, intervals);
        assert!(keys.is_sorted());
        let magnitudes: Vec<u64> = keys.iter().rev().map(|key| key.unsigned_abs()).collect();
        assert_eq!(magnitudes, expected);
    }
    if high < 1 << 63 {
        let keys = candidates(&[low as i64, high as i64], Region::Positive, intervals);
        assert_eq!(
            keys.iter().map(|&key| key as u64).collect::<Vec<u64>>(),
            expected
        );
    }
    if high <= 1 << 31 {
        let negate = |magnitude: u64| (magnitude as i32).wrapping_neg();
        let keys = candidates(&[negate(low), negate(high)], Region::Negative, intervals);
        let magnitudes = keys.iter().rev().map(|key| u64::from(key.unsigned_abs()));
        assert_eq!(magnitudes.collect::<Vec<u64>>(), expected);
    }
    if high < 1 << 31 {
        let keys = candidates(&[low as i32, high as i32], Region::Positive, intervals);
        assert_eq!(
            keys.iter().map(|&key| key as u64).collect::<Vec<u64>>(),
            expected
        );
    }
}

#[test]
fn worked_example_matches_documented_boundaries() {
    assert_eq!(candidates(&[1_u64, 1_000], Region::Positive, 3), [334, 667]);
    assert_eq!(
        candidates(&[-1_i32, -1_000], Region::Negative, 3),
        [-667, -334]
    );
    assert_eq!(
        candidates(&[1.0_f64, 1_000.0], Region::Positive, 3),
        [334.0, 667.0]
    );
}

#[test]
fn small_integer_ranges_are_exact() {
    for low in 1..20 {
        for high in low + 1..24 {
            for intervals in 2..30 {
                check_integers(low, high, intervals);
            }
        }
    }
}

#[test]
fn extreme_integer_ranges_do_not_overflow() {
    let edges = [1, 2, (1 << 31) - 1, 1 << 31, u64::from(u32::MAX), 1 << 32];
    let edges = [
        edges.as_slice(),
        &[(1 << 63) - 1, 1 << 63, u64::MAX - 1, u64::MAX],
    ]
    .concat();
    for (position, &low) in edges.iter().enumerate() {
        for &high in &edges[position + 1..] {
            for intervals in [2, 3, 255, 256, 1_000] {
                check_integers(low, high, intervals);
            }
        }
    }
}

#[test]
fn keys_in_one_cell_differ_by_at_most_the_lemma_7_bound() {
    for (low, high) in [(1_u64, 10), (5, 1_000), (1, u64::MAX)] {
        for intervals in [2, 3, 16, 256] {
            let mut edges = candidates(&[low, high], Region::Positive, intervals);
            edges.insert(0, low);
            edges.push(high);
            let limit = (high - low).div_ceil(intervals as u64);
            assert!(edges.windows(2).all(|cell| cell[1] - cell[0] <= limit));
        }
    }
}

#[test]
fn exact_float_grids_scale_over_the_whole_exponent_range() {
    // Multiplying by a power of two is exact, including for these subnormal results.
    for exponent in [-1_074, -1_060, -1_022, -300, 0, 300, 1_020] {
        // Two factors, because 2^-1074 cannot be computed directly by powi.
        let scale = 2.0_f64.powi(exponent / 2) * 2.0_f64.powi(exponent - exponent / 2);
        let keys = [1.0, 9.0].map(|key| key * scale);
        let expected = [3.0, 5.0, 7.0].map(|key| key * scale);
        assert_eq!(candidates(&keys, Region::Positive, 4), expected);
        let mirrored = candidates(&keys.map(|key| -key), Region::Negative, 4);
        assert_eq!(mirrored, [-7.0, -5.0, -3.0].map(|key| key * scale));
    }
    for exponent in [-149, -126, 0, 124] {
        let scale = 2.0_f64.powi(exponent) as f32;
        let keys = [1.0, 9.0].map(|key| key * scale);
        let expected = [3.0, 5.0, 7.0].map(|key| key * scale);
        assert_eq!(candidates(&keys, Region::Positive, 4), expected);
    }
}

#[test]
fn rounded_float_candidates_stay_ordered_and_inside_the_region() {
    let keys = [
        5e-324,
        1e-310,
        f64::MIN_POSITIVE,
        0.1,
        1.0,
        1.0 + f64::EPSILON,
        1e300,
        f64::MAX,
    ];
    for (position, &low) in keys.iter().enumerate() {
        for &high in &keys[position + 1..] {
            for intervals in [2, 3, 7, 256, 1_000] {
                let grid = candidates(&[low, high], Region::Positive, intervals);
                assert_eq!(grid.len(), intervals - 1);
                assert!(grid.is_sorted());
                assert!(grid.iter().all(|key| (low..=high).contains(key)));
                let mirrored = candidates(&[-low, -high], Region::Negative, intervals);
                assert!(mirrored.iter().rev().map(|key| -key).eq(grid));
            }
        }
    }
    let grid = candidates(&[f32::from_bits(1), f32::MAX], Region::Positive, 1_000);
    assert!(grid.is_sorted() && grid.iter().all(|key| key.is_normal()));
}

#[test]
fn regions_without_a_linear_grid_have_no_candidates() {
    let nan = f64::from_bits(f64::NAN.to_bits() | 1);
    let keys = [
        -nan,
        -f64::NAN,
        f64::NEG_INFINITY,
        -2.0,
        -0.0,
        0.0,
        f64::INFINITY,
        f64::NAN,
        nan,
    ];
    let bounds = Bounds::of(&keys);
    for region in Region::ALL {
        // The negative region is constant and the positive region is absent.
        assert_eq!(linear_candidates(&bounds, region, &config(8)), []);
    }
    let empty = Bounds::<u32>::EMPTY;
    assert_eq!(linear_candidates(&empty, Region::Positive, &config(8)), []);
}

#[test]
fn each_region_uses_its_own_bounds() {
    let keys = [-9_i64, 0, 100, -1, 500];
    assert_eq!(candidates(&keys, Region::Negative, 4), [-7, -5, -3]);
    assert_eq!(candidates(&keys, Region::Positive, 4), [200, 300, 400]);
}
