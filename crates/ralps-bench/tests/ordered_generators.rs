//! Checks the ascending, descending and cluster inputs (R13).
//!
//! The seeds are fixed, so the statistical tests always give the same result.

mod common;

use std::fmt::Debug;

use common::{assert_distribution, assert_frequencies, bits, COUNT};
use ralps_bench::{
    ascending, clusters, descending, duplicates, uniform, GeneratedKey, GeneratorError,
};
use ralps_core::{check_sorted, SortKey};

#[test]
fn ordered_inputs_keep_every_key() {
    fn check<K: SortKey>(keys: Vec<K>) {
        // This check does not call the sort that arranges the keys.
        let sorted = ascending(keys.clone());
        check_sorted(&keys, &sorted).unwrap();
        let mut reversed = descending(keys.clone());
        assert!(reversed
            .windows(2)
            .all(|pair| pair[0].total_order(&pair[1]).is_ge()));
        reversed.reverse();
        check_sorted(&keys, &reversed).unwrap();
        // An arranged input does not change when it is arranged again.
        assert_eq!(bits(&ascending(sorted.clone())), bits(&sorted));
        assert_eq!(bits(&ascending(reversed)), bits(&sorted));
    }
    fn check_type<K: GeneratedKey>(low: K, high: K) {
        for count in [0, 1, 2, 3_000] {
            check(uniform(low, high, count, 1).unwrap());
        }
    }
    check_type(0, u32::MAX);
    check_type(0, u64::MAX);
    check_type(i32::MIN, i32::MAX);
    check_type(i64::MIN, i64::MAX);
    check_type(f32::MIN, f32::MAX);
    check_type(f64::MIN, f64::MAX);
    check_type(0_u32, 10);

    let special = [
        f64::NAN,
        -f64::NAN,
        f64::from_bits(0x7ff0_0000_0000_0001),
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
    ];
    check(duplicates(&special, 3_000, 2).unwrap());
}

#[test]
fn ordered_inputs_are_sequences_of_the_total_order() {
    let keys = vec![3, -1, 3, i32::MIN, 0];
    assert_eq!(ascending(keys.clone()), [i32::MIN, -1, 0, 3, 3]);
    assert_eq!(descending(keys), [3, 3, 0, -1, i32::MIN]);
    let keys = vec![0.0_f32, f32::NAN, -0.0, -f32::NAN];
    let expected = [-f32::NAN, -0.0, 0.0, f32::NAN];
    assert_eq!(bits(&ascending(keys)), bits(&expected));
}

#[test]
fn cluster_sequences_match_an_independent_reference() {
    // Computed in Python.
    let far = -1_000_000_000_000_000_i64;
    let high = 1_i64 << 62;
    let ranges = [(far, far + 9), (-3, 3), (high, high + 1_000)];
    assert_eq!(
        clusters(&ranges, 8, 42).unwrap(),
        [high + 160, far + 3, far + 8, far + 8, 1, far + 4, 0, -2]
    );
    let ranges = [(1.0_f64, 1.000_000_1), (1e6, 1e6 + 1e-3)];
    assert_eq!(
        bits(&clusters(&ranges, 4, 42).unwrap()),
        [
            0x412e_8480_0014_f5b4,
            0x3ff0_0000_093d_42b6,
            0x3ff0_0000_174e_6afc,
            0x3ff0_0000_157d_e67e
        ]
    );
}

#[test]
fn clusters_and_their_keys_are_uniform() {
    // The width of a cluster does not change its weight. The last range is a single key.
    let top = u64::MAX;
    let ranges = [(0, 4), (1 << 40, (1 << 40) + 1), (top - 2, top), (500, 500)];
    let keys = clusters(&ranges, COUNT, 3).unwrap();
    let mut categories = Vec::new();
    let mut weights = Vec::new();
    for (low, high) in ranges {
        let width = high - low + 1;
        weights.extend((0..width).map(|_| 1.0 / width as f64));
    }
    for key in keys {
        let mut first = 0;
        for (low, high) in ranges {
            if (low..=high).contains(&key) {
                categories.push(first + (key - low));
            }
            first += high - low + 1;
        }
    }
    assert_eq!(categories.len(), COUNT);
    assert_frequencies(&categories, 0, &weights);

    // Two narrow float clusters that are far apart, one of them repeated.
    let (near, far) = ((1.0, 1.0 + 1e-9), (1e200, 1e200 * (1.0 + 1e-9)));
    let keys = clusters(&[near, far, far], COUNT, 4).unwrap();
    let is_far: Vec<u64> = keys.iter().map(|&key| u64::from(key > 2.0)).collect();
    assert_frequencies(&is_far, 0, &[1.0, 2.0]);
    let (first, second): (Vec<f64>, Vec<f64>) = keys.iter().partition(|&&key| key < 2.0);
    for ((low, high), part) in [(near, first), (far, second)] {
        assert_distribution(part, |key| (key - low) / (high - low));
    }
}

#[test]
fn cluster_keys_depend_only_on_the_arguments() {
    fn check<K: GeneratedKey>(ranges: &[(K, K)]) {
        let keys = clusters(ranges, 2_000, 7).unwrap();
        assert_eq!(keys.len(), 2_000);
        let is_inside = |key: &K| {
            ranges
                .iter()
                .any(|(low, high)| low.total_order(key).is_le() && key.total_order(high).is_le())
        };
        assert!(keys.iter().all(is_inside));
        assert_eq!(bits(&clusters(ranges, 2_000, 7).unwrap()), bits(&keys));
        assert_eq!(bits(&clusters(ranges, 10, 7).unwrap()), bits(&keys[..10]));
        assert_ne!(bits(&clusters(ranges, 2_000, 8).unwrap()), bits(&keys));
        assert!(clusters(ranges, 0, 7).unwrap().is_empty());
    }
    check(&[(0, 3), (u32::MAX - 3, u32::MAX)]);
    check(&[(0, 3), (u64::MAX - 3, u64::MAX)]);
    check(&[(i32::MIN, i32::MIN + 3), (i32::MAX, i32::MAX)]);
    check(&[(i64::MIN, i64::MIN + 3), (-1, 1), (i64::MAX - 3, i64::MAX)]);
    check(&[(f32::MIN, f32::MIN.next_up()), (-0.0, 0.0), (1.0, 1.5)]);
    check(&[(f64::MIN, f64::MAX), (1.0, 1.0_f64.next_up())]);
}

#[test]
fn invalid_ranges_are_rejected() {
    fn rejects<K: Debug>(result: Result<Vec<K>, GeneratorError>, expected: GeneratorError) {
        assert_eq!(result.map(|_| ()), Err(expected));
    }
    use GeneratorError::{NonFiniteBound, NothingToChoose, ReversedBounds};

    // Invalid ranges are reported even when no key is requested.
    rejects(clusters::<u32>(&[], 0, 0), NothingToChoose);
    // The invalid range comes after a valid one.
    rejects(clusters(&[(0, 1), (2, 1)], 1, 0), ReversedBounds);
    for bound in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        rejects(clusters(&[(0.0, 1.0), (bound, 1.0)], 1, 0), NonFiniteBound);
        rejects(clusters(&[(0.0, 1.0), (1.0, bound)], 1, 0), NonFiniteBound);
    }
}
