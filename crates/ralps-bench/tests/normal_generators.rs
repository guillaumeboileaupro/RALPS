//! Checks the seeded normal and lognormal generators (R13).
//!
//! The seeds are fixed, so the statistical tests always give the same result.

mod common;

use std::f64::consts::PI;
use std::fmt::Debug;

use common::{assert_distribution, assert_frequencies, bits, COUNT};
use ralps_bench::{log_normal, normal, GeneratedKey, GeneratorError};

/// Cumulative standard normal distribution, from its Taylor series.
fn cumulative(value: f64) -> f64 {
    if value.abs() > 7.0 {
        return f64::from(value > 0.0);
    }
    let mut term = value;
    let mut sum = value;
    for index in 1..200 {
        term *= value * value / f64::from(2 * index + 1);
        sum += term;
    }
    0.5 + sum * (-value * value / 2.0).exp() / (2.0 * PI).sqrt()
}

fn assert_close(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len());
    for (actual, expected) in actual.iter().zip(expected) {
        assert!(
            (actual / expected - 1.0).abs() < 1e-14,
            "{actual} {expected}"
        );
    }
}

#[test]
fn sequences_match_an_independent_reference() {
    // Computed in Python with 50 decimal digits.
    let expected = [
        0.492_950_655_817_374_9,
        -1.281_077_347_877_702_4,
        -0.601_877_981_095_733_1,
        -1.542_360_681_835_265_5,
    ];
    assert_close(&normal(0.0, 1.0, 4, 42).unwrap(), &expected);
    let expected = [
        53.833_788_638_220_05,
        1.549_365_208_658_444_6,
        6.026_967_835_840_892,
        0.918_768_250_952_089_2,
    ];
    assert_close(&log_normal(3.0, 2.0, 4, 42).unwrap(), &expected);
    assert_eq!(
        normal::<i64>(-50.0, 1e6, 4, 42).unwrap(),
        [492_901, -1_281_127, -601_928, -1_542_411]
    );
    // Two negative values are drawn again.
    assert_eq!(
        normal::<u32>(10.0, 20.0, 6, 42).unwrap(),
        [20, 49, 22, 38, 3, 24]
    );
    assert_eq!(
        log_normal::<u64>(10.0, 4.0, 4, 42).unwrap(),
        [158_230, 131, 1_983, 46]
    );
}

#[test]
fn float_keys_follow_the_distributions() {
    for (mean, deviation) in [(0.0, 1.0), (-3.0, 0.5), (1e300, 1e290)] {
        let keys = normal(mean, deviation, COUNT, 1).unwrap();
        assert_distribution(keys, |key| cumulative((key - mean) / deviation));
    }
    let keys = normal::<f32>(5.0, 2.0, COUNT, 2).unwrap();
    assert_distribution(keys.into_iter().map(f64::from).collect(), |key| {
        cumulative((key - 5.0) / 2.0)
    });
    for (mean, deviation) in [(0.0, 1.0), (10.0, 3.0), (-600.0, 20.0)] {
        let keys = log_normal(mean, deviation, COUNT, 3).unwrap();
        assert_distribution(keys, |key: f64| cumulative((key.ln() - mean) / deviation));
    }
    let keys = log_normal::<f32>(1.0, 4.0, COUNT, 4).unwrap();
    assert_distribution(keys.into_iter().map(f64::from).collect(), |key| {
        cumulative((key.ln() - 1.0) / 4.0)
    });
}

#[test]
fn widest_float_deviation_is_only_truncated() {
    // The deviation times the standard value can overflow when the key is valid.
    for mean in [-1.0, 0.0, 0.5, 1.0] {
        let keys = normal::<f64>(mean * f64::MAX, f64::MAX, COUNT, 9).unwrap();
        let scaled = keys.into_iter().map(|key| key / f64::MAX).collect();
        let (low, high) = (cumulative(-1.0 - mean), cumulative(1.0 - mean));
        assert_distribution(scaled, |key| (cumulative(key - mean) - low) / (high - low));
    }
}

#[test]
fn tails_are_not_cut() {
    // The statistic of the other tests is not sensitive to rare keys.
    let keys = normal::<f64>(0.0, 1.0, 1_000_000, 5).unwrap();
    for limit in [2.0, 3.0, 4.0] {
        let probability = cumulative(-limit);
        let expected = probability * keys.len() as f64;
        for sign in [-1.0, 1.0] {
            let count = keys.iter().filter(|&&key| key * sign > limit).count() as f64;
            assert!(
                (count - expected).abs() < 5.0 * expected.sqrt(),
                "{count} {expected}"
            );
        }
    }
}

#[test]
fn integer_keys_are_rounded_and_truncated_to_their_range() {
    /// Group the keys above `last`, so that every expected count is large.
    fn grouped(keys: Vec<u64>, last: u64) -> Vec<u64> {
        keys.into_iter().map(|key| key.min(last + 1)).collect()
    }
    fn weights(first: u64, last: u64, cumulative: impl Fn(f64) -> f64) -> Vec<f64> {
        let mut weights: Vec<f64> = (first..=last)
            .map(|key| cumulative(key as f64 + 0.5) - cumulative(key as f64 - 0.5))
            .collect();
        weights.push(1.0 - cumulative(last as f64 + 0.5));
        weights
    }
    let keys = normal(0.0, 3.0, COUNT, 6).unwrap();
    assert_frequencies(
        &grouped(keys, 8),
        0,
        &weights(0, 8, |x| cumulative(x / 3.0)),
    );
    let keys = log_normal(1.0, 1.0, COUNT, 7).unwrap();
    assert_frequencies(
        &grouped(keys, 12),
        1,
        // A rounded zero is not a positive key.
        &weights(1, 12, |x| cumulative(x.ln() - 1.0)),
    );

    let keys = normal::<i32>(f64::from(i32::MAX), 1e3, COUNT, 8).unwrap();
    let distances: Vec<f64> = keys.iter().map(|&key| f64::from(i32::MAX - key)).collect();
    // Half of a normal distribution. The rounding is small compared to the deviation.
    let mean = distances.iter().sum::<f64>() / COUNT as f64;
    assert!(
        (mean / (1e3 * (2.0 / PI).sqrt()) - 1.0).abs() < 0.01,
        "{mean}"
    );
}

#[test]
fn lognormal_values_are_rounded_at_both_ends_of_the_range() {
    // Near the maximum, one key is 1 / (u32::MAX * 1e-10) deviations wide.
    let maximum = f64::from(u32::MAX);
    let keys = log_normal::<u32>(maximum.ln(), 1e-10, COUNT, 9).unwrap();
    let distances: Vec<u64> = keys
        .iter()
        .map(|&key| u64::from((u32::MAX - key).min(2)))
        .collect();
    let below = |distance: f64| cumulative((0.5 - distance) / (maximum * 1e-10));
    let weights = [below(0.0) - below(1.0), below(1.0) - below(2.0), below(2.0)];
    assert_frequencies(&distances, 0, &weights);

    assert_eq!(
        log_normal::<u32>((maximum + 0.25).ln(), 0.0, 1, 9).unwrap(),
        [u32::MAX]
    );
    assert!(log_normal::<u32>((maximum + 0.75).ln(), 0.0, 1, 9).is_err());
    assert_eq!(log_normal::<u32>(0.500_1_f64.ln(), 0.0, 1, 9).unwrap(), [1]);
    assert!(log_normal::<u32>(0.499_9_f64.ln(), 0.0, 1, 9).is_err());
}

#[test]
fn keys_depend_only_on_the_arguments() {
    fn check<K: GeneratedKey>(generate: impl Fn(usize, u64) -> Result<Vec<K>, GeneratorError>) {
        let keys = generate(2_000, 7).unwrap();
        assert_eq!(keys.len(), 2_000);
        assert_eq!(bits(&generate(2_000, 7).unwrap()), bits(&keys));
        assert_eq!(bits(&generate(10, 7).unwrap()), bits(&keys[..10]));
        assert_ne!(bits(&generate(2_000, 8).unwrap()), bits(&keys));
        assert!(generate(0, 7).unwrap().is_empty());
    }
    check(|count, seed| normal::<u32>(1e9, 1e8, count, seed));
    check(|count, seed| normal::<u64>(1e19, 1e18, count, seed));
    check(|count, seed| normal::<i32>(0.0, 1e5, count, seed));
    check(|count, seed| normal::<i64>(0.0, 1e15, count, seed));
    check(|count, seed| normal::<f32>(0.0, 1.0, count, seed));
    check(|count, seed| log_normal::<u32>(8.0, 3.0, count, seed));
    check(|count, seed| log_normal::<i32>(8.0, 3.0, count, seed));
    check(|count, seed| log_normal::<i64>(20.0, 6.0, count, seed));
    check(|count, seed| log_normal::<f64>(0.0, 2.0, count, seed));
}

#[test]
fn extreme_parameters_give_valid_keys() {
    const FEW: usize = 1_000;

    // The widest deviations, with the center at each end of the key range.
    for mean in [f64::MIN, 0.0, f64::MAX] {
        let keys = normal::<f64>(mean, f64::MAX, FEW, 9).unwrap();
        assert!(keys.iter().all(|key| key.is_finite()));
    }
    let keys = normal::<f32>(f64::from(f32::MAX), 2.0 * f64::from(f32::MAX), FEW, 9).unwrap();
    assert!(keys.iter().all(|key| key.is_finite()));
    assert_eq!(
        normal::<i64>(i64::MIN as f64, 1e19, FEW, 9).unwrap().len(),
        FEW
    );

    let (low, high) = (f64::MIN_POSITIVE.ln() + 1e-9, f64::MAX.ln() - 1e-9);
    for center in [low, 0.0, high] {
        let keys = log_normal::<f64>(center, high - low, FEW, 9).unwrap();
        assert!(keys.iter().all(|key| key.is_normal() && *key > 0.0));
        let keys = log_normal::<f32>(center / 10.0, 170.0, FEW, 9).unwrap();
        assert!(keys.iter().all(|key| key.is_normal() && *key > 0.0));
    }
    for center in [0.0, 22.0] {
        assert!(!log_normal::<u32>(center, 22.0, FEW, 9)
            .unwrap()
            .contains(&0));
        assert!(log_normal::<i32>(center.min(21.0), 21.0, FEW, 9)
            .unwrap()
            .iter()
            .all(|&key| key > 0));
    }

    // Without deviation, every key is the center.
    assert_eq!(normal::<i32>(-2.5, 0.0, 3, 9).unwrap(), [-3; 3]);
    assert_eq!(
        normal::<u32>(f64::from(u32::MAX), 0.0, 3, 9).unwrap(),
        [u32::MAX; 3]
    );
    assert_eq!(normal::<f64>(f64::MAX, 0.0, 3, 9).unwrap(), [f64::MAX; 3]);
    assert_eq!(log_normal::<u64>(0.0, 0.0, 3, 9).unwrap(), [1; 3]);
}

#[test]
fn invalid_parameters_are_rejected() {
    fn rejects<K: Debug>(result: Result<Vec<K>, GeneratorError>, expected: GeneratorError) {
        assert_eq!(result.map(|_| ()), Err(expected));
    }
    use GeneratorError::{CenterOutsideKeyRange, InvalidDeviation};

    for center in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        rejects(normal::<f64>(center, 1.0, 1, 0), CenterOutsideKeyRange);
        rejects(normal::<i32>(center, 1.0, 1, 0), CenterOutsideKeyRange);
        rejects(log_normal::<f64>(center, 1.0, 1, 0), CenterOutsideKeyRange);
    }
    rejects(normal::<u32>(-1.0, 1.0, 1, 0), CenterOutsideKeyRange);
    rejects(
        normal::<u32>(4_294_967_296.0, 1.0, 1, 0),
        CenterOutsideKeyRange,
    );
    // This value is 2^64, one more than the largest key.
    rejects(
        normal::<u64>(u64::MAX as f64, 1.0, 1, 0),
        CenterOutsideKeyRange,
    );
    rejects(normal::<f32>(1e39, 1.0, 1, 0), CenterOutsideKeyRange);
    // The median would round to zero, be subnormal or be above the largest key.
    rejects(log_normal::<u64>(-1.0, 1.0, 1, 0), CenterOutsideKeyRange);
    rejects(log_normal::<f64>(-710.0, 1.0, 1, 0), CenterOutsideKeyRange);
    rejects(log_normal::<f64>(710.0, 1.0, 1, 0), CenterOutsideKeyRange);
    rejects(log_normal::<i32>(21.6, 1.0, 1, 0), CenterOutsideKeyRange);

    for deviation in [-1.0, f64::NAN, f64::INFINITY] {
        rejects(normal::<f64>(0.0, deviation, 1, 0), InvalidDeviation);
        rejects(normal::<u64>(0.0, deviation, 1, 0), InvalidDeviation);
        rejects(log_normal::<f32>(0.0, deviation, 1, 0), InvalidDeviation);
    }
    // Almost every value would be drawn again.
    rejects(normal::<u32>(0.0, 1e10, 1, 0), InvalidDeviation);
    rejects(log_normal::<u32>(0.0, 23.0, 1, 0), InvalidDeviation);
    // Invalid parameters are reported even when no key is requested.
    rejects(normal::<u32>(-1.0, 1.0, 0, 0), CenterOutsideKeyRange);
}
