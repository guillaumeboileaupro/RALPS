//! Statistical checks shared by the generator tests.

// Each test file compiles its own copy and can leave a function unused.
#![allow(dead_code)]

use std::f64::consts::PI;

use ralps_core::SortKey;

pub const COUNT: usize = 100_000;

pub fn bits<K: SortKey>(keys: &[K]) -> Vec<K::Bits> {
    keys.iter().map(|key| key.key_bits()).collect()
}

/// Check small integer keys against exact weights with a chi-square statistic.
pub fn assert_frequencies(keys: &[u64], low: u64, weights: &[f64]) {
    let mut counts = vec![0_u32; weights.len()];
    for &key in keys {
        counts[usize::try_from(key - low).unwrap()] += 1;
    }
    let total: f64 = weights.iter().sum();
    let statistic: f64 = counts
        .iter()
        .zip(weights)
        .map(|(&count, weight)| {
            let expected = keys.len() as f64 * weight / total;
            (f64::from(count) - expected).powi(2) / expected
        })
        .sum();
    // Mean plus five standard deviations of the chi-square distribution.
    let freedom = (weights.len() - 1) as f64;
    let limit = freedom + 5.0 * (2.0 * freedom).sqrt();
    assert!(statistic < limit, "{statistic} >= {limit}, {counts:?}");
}

/// Check keys against a continuous distribution with the Kolmogorov-Smirnov statistic.
pub fn assert_distribution(mut keys: Vec<f64>, cumulative: impl Fn(f64) -> f64) {
    keys.sort_by(f64::total_cmp);
    let count = keys.len() as f64;
    let distance = keys
        .iter()
        .enumerate()
        .map(|(index, &key)| {
            let expected = cumulative(key);
            let below = expected - index as f64 / count;
            below.max((index + 1) as f64 / count - expected)
        })
        .fold(0.0, f64::max);
    // A correct generator exceeds this limit with probability below 0.001.
    assert!(distance * count.sqrt() < 1.95, "{distance}");
}

/// Compare calculated keys with exact values.
pub fn assert_close(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len());
    for (actual, expected) in actual.iter().zip(expected) {
        assert!(
            (actual / expected - 1.0).abs() < 1e-14,
            "{actual} {expected}"
        );
    }
}

/// Cumulative standard normal distribution, from its Taylor series.
pub fn cumulative(value: f64) -> f64 {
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
