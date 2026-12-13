//! Checks the geometric boundary candidates of METHOD.md, Section 3, on every key region.

use ralps_core::{geometric_candidates, Bounds, Region, SortConfig, SortKey, SortParameters};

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
    geometric_candidates(&Bounds::of(keys), region, &config(intervals))
}

#[test]
fn worked_example_matches_documented_boundaries() {
    assert_eq!(candidates(&[1_u64, 1_000], Region::Positive, 3), [10, 100]);
    assert_eq!(candidates(&[1_u32, 1_000], Region::Positive, 3), [10, 100]);
    assert_eq!(
        candidates(&[-1_i32, -1_000], Region::Negative, 3),
        [-100, -10]
    );
    assert_eq!(
        candidates(&[-1_i64, -1_000], Region::Negative, 3),
        [-100, -10]
    );
}

#[test]
fn small_integer_candidates_are_the_nearest_integers() {
    // c is nearest to (low^(B-i) * high^i)^(1/B). Raising 2c - 1 and 2c + 1 to the power B avoids
    // roots, logarithms and rounding.
    for low in 1..30_u64 {
        for high in (low + 1..60).chain([100, 500, 1_000]) {
            for intervals in 2..=8_u32 {
                let grid = candidates(&[low, high], Region::Positive, intervals as usize);
                assert_eq!(grid.len(), intervals as usize - 1);
                for (index, &key) in (1..).zip(&grid) {
                    let (low, high, key) = (u128::from(low), u128::from(high), u128::from(key));
                    let target =
                        2_u128.pow(intervals) * low.pow(intervals - index) * high.pow(index);
                    assert!((2 * key - 1).pow(intervals) <= target);
                    assert!(target <= (2 * key + 1).pow(intervals));
                }
            }
        }
    }
}

#[test]
fn wide_integer_grids_follow_the_powers_of_two() {
    // Rounding in ln and exp exceeds one unit for large magnitudes, so only small ones are exact.
    fn check(magnitudes: impl Iterator<Item = u64>, count: u32) {
        let mut checked = 0;
        for (shift, magnitude) in (1..).zip(magnitudes) {
            let error = magnitude.abs_diff(1 << shift);
            let allowed = if shift <= 40 {
                0.0
            } else {
                1e-12 * 2.0_f64.powi(shift)
            };
            assert!(error as f64 <= allowed, "2^{shift}: {magnitude}");
            checked += 1;
        }
        assert_eq!(checked, count);
    }
    let grid = candidates(&[1, 1_u64 << 63], Region::Positive, 63);
    check(grid.into_iter(), 62);
    let grid = candidates(&[-1, i64::MIN], Region::Negative, 63);
    check(grid.iter().rev().map(|key| key.unsigned_abs()), 62);
    let grid = candidates(&[-1, i32::MIN], Region::Negative, 31);
    check(
        grid.iter().rev().map(|key| u64::from(key.unsigned_abs())),
        30,
    );
}

#[test]
fn float_candidates_have_a_constant_ratio() {
    for (low, high) in [
        (1.0, 1_000.0),
        (1e-300, 1e300),
        (f64::MIN_POSITIVE, f64::MAX),
        (3.0, 3.5),
    ] {
        for intervals in [2, 3, 16, 256] {
            let mut edges = vec![low];
            edges.extend(candidates(&[low, high], Region::Positive, intervals));
            edges.push(high);
            // Each edge divides two ratios that must be equal, up to the rounding of ln and exp.
            for triple in edges.windows(3) {
                let relative = (triple[1] / triple[0]) / (triple[2] / triple[1]);
                assert!((relative - 1.0).abs() < 1e-11, "{low} {high} {intervals}");
            }
        }
    }
}

#[test]
fn candidates_stay_inside_the_bounds_at_the_limits_of_each_type() {
    fn check<K: SortKey>(low: K, high: K) {
        for intervals in [2, 3, 255, 1_000] {
            let region = low.region();
            let grid = candidates(&[low, high], region, intervals);
            assert_eq!(grid.len(), intervals - 1);
            for key in grid {
                assert_eq!(key.region(), region);
                assert!(low.total_order(&key).is_le() && key.total_order(&high).is_le());
            }
        }
    }
    check(1, u64::MAX);
    check(u64::MAX - 1, u64::MAX);
    check(u64::MAX - 1_000, u64::MAX - 1);
    check((1_u64 << 53) + 1, (1 << 53) + 3);
    check(i64::MAX - 1_000, i64::MAX - 1);
    check(i64::MIN, i64::MIN + 1);
    check(i64::MIN + 1, -1);
    check(u32::MAX - 1, u32::MAX);
    check(i32::MIN, i32::MIN + 1);
    check(f64::from_bits(1), f64::MAX);
    check(f64::MAX.next_down(), f64::MAX);
    check(f64::MIN, f64::MIN.next_up());
    check(f64::from_bits(1), f64::from_bits(2));
    check(f32::from_bits(1), f32::MAX);
    check(f32::MAX.next_down(), f32::MAX);
    check(f32::MIN, -f32::from_bits(1));
}

#[test]
fn negative_grid_mirrors_the_positive_grid() {
    for (low, high) in [(1.0_f64, 1_000.0), (5e-324, 1e-310), (0.1, f64::MAX)] {
        for intervals in [2, 7, 256] {
            let positive = candidates(&[low, high], Region::Positive, intervals);
            let negative = candidates(&[-low, -high], Region::Negative, intervals);
            assert!(negative.iter().rev().map(|key| -key).eq(positive));
        }
    }
}

#[test]
fn signed_input_builds_one_grid_per_region() {
    let keys = [
        -1_000.0,
        f64::NEG_INFINITY,
        16.0,
        -0.0,
        0.0,
        f64::NAN,
        1.0,
        -1.0,
        f64::INFINITY,
    ];
    let bounds = Bounds::of(&keys);
    for region in Region::ALL {
        let grid = geometric_candidates(&bounds, region, &config(4));
        // 1000^(1/4) is the square root of the square root of 1000.
        let root = 1_000.0_f64.sqrt().sqrt();
        let expected = match region {
            Region::Negative => vec![-root.powi(3), -root.powi(2), -root],
            Region::Positive => vec![2.0, 4.0, 8.0],
            _ => vec![],
        };
        assert_eq!(grid.len(), expected.len(), "{region:?}");
        for (key, value) in grid.iter().zip(&expected) {
            assert!((key / value - 1.0).abs() < 1e-12, "{region:?}");
        }
    }
    // Constant and empty regions have no grid either.
    assert!(candidates(&[5_u32, 5], Region::Positive, 4).is_empty());
    assert!(candidates::<u32>(&[], Region::Positive, 4).is_empty());
}
