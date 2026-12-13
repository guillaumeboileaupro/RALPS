//! Checks the seeded exponential, Pareto and Zipf generators (R13).
//!
//! The seeds are fixed, so the statistical tests always give the same result.

mod common;

use std::fmt::Debug;

use common::{assert_close, assert_distribution, assert_frequencies, bits, COUNT};
use ralps_bench::{exponential, pareto, zipf, GeneratedKey, GeneratorError};

/// Probability of each integer key from `first` to `last`, then of all larger keys.
fn rounded_weights(first: u64, last: u64, cumulative: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut weights: Vec<f64> = (first..=last)
        .map(|key| cumulative(key as f64 + 0.5) - cumulative(key as f64 - 0.5))
        .collect();
    weights.push(1.0 - cumulative(last as f64 + 0.5));
    weights
}

/// Group the keys above `last`, so that every expected count is large.
fn grouped(keys: Vec<u64>, last: u64) -> Vec<u64> {
    keys.into_iter().map(|key| key.min(last + 1)).collect()
}

#[test]
fn sequences_match_an_independent_reference() {
    // Computed in Python with 50 decimal digits.
    let expected = [
        3.382_776_495_610_036,
        0.435_616_794_219_107_26,
        0.816_407_693_165_666_5,
        1.054_713_146_787_867_2,
    ];
    assert_close(&exponential(2.5, 4, 42).unwrap(), &expected);
    assert_eq!(
        exponential::<u32>(1_000.0, 4, 42).unwrap(),
        [1_353, 174, 327, 422]
    );
    let expected = [
        7.394_126_884_467_746,
        3.369_541_787_862_759_4,
        3.729_674_658_187_785,
        3.974_381_457_458_486_4,
    ];
    assert_close(&pareto(3.0, 1.5, 4, 42).unwrap(), &expected);
    assert_eq!(
        pareto::<u64>(10.0, 0.25, 4, 42).unwrap(),
        [2_242, 20, 37, 54]
    );
    assert_eq!(
        zipf::<u32>(1_000, 1.0, 8, 42).unwrap(),
        [148, 8, 7, 77, 48, 4, 1, 1]
    );
    assert_eq!(
        zipf::<i64>(10, 2.5, 8, 42).unwrap(),
        [2, 1, 1, 1, 1, 1, 1, 1]
    );
    assert_eq!(
        zipf::<u64>(u64::MAX, 0.5, 4, 42).unwrap(),
        [
            10_698_285_082_918_221_953,
            1_196_767_303_740_719_679,
            1_037_993_606_271_791_485,
            5_556_628_931_283_961_455
        ]
    );
}

#[test]
fn exponential_keys_follow_the_truncated_distribution() {
    for mean in [1.0, 1e-300, 1e300, f64::MAX / 2.0, f64::MAX] {
        let keys = exponential::<f64>(mean, COUNT, 1).unwrap();
        let kept = -(-f64::MAX / mean).exp_m1();
        assert_distribution(keys, |key| -(-key / mean).exp_m1() / kept);
    }
    let maximum = f64::from(f32::MAX);
    let keys = exponential::<f32>(maximum, COUNT, 2).unwrap();
    assert_distribution(keys.into_iter().map(f64::from).collect(), |key| {
        (-key / maximum).exp_m1() / (-1.0_f64).exp_m1()
    });
    let maximum = f64::from(i32::MAX);
    let keys = exponential::<i32>(maximum, COUNT, 3).unwrap();
    assert_distribution(keys.into_iter().map(f64::from).collect(), |key| {
        (-key / maximum).exp_m1() / (-1.0_f64).exp_m1()
    });
    for mean in [0.3, 2.0] {
        let cumulative = |value: f64| -(-value.max(0.0) / mean).exp_m1();
        let last = (mean * 4.0) as u64;
        let keys = exponential(mean, COUNT, 4).unwrap();
        let weights = rounded_weights(0, last, cumulative);
        assert_frequencies(&grouped(keys, last), 0, &weights);
    }
}

#[test]
fn pareto_keys_follow_the_truncated_distribution() {
    fn check<K: GeneratedKey>(
        (minimum, shape): (f64, f64),
        maximum: f64,
        real: impl Fn(&K) -> f64,
    ) {
        let keys = pareto::<K>(minimum, shape, COUNT, 5).unwrap();
        let cumulative = |value: f64| -(-shape * (value.ln() - minimum.ln())).exp_m1();
        let kept = cumulative(maximum);
        assert_distribution(keys.iter().map(real).collect(), |key| {
            cumulative(key) / kept
        });
    }
    // The last two cases use the whole range, where the factor alone exceeds the largest float.
    for parameters in [
        (1.0, 1.0),
        (3.0, 0.1),
        (1e300, 4.0),
        (f64::MAX / 2.0, 1.0),
        (f64::MIN_POSITIVE, 0.01),
        (f64::MIN_POSITIVE, 0.000_5),
    ] {
        check::<f64>(parameters, f64::MAX, |&key| key);
    }
    let maximum = f64::from(f32::MAX);
    check::<f32>((f64::from(f32::MIN_POSITIVE), 0.005), maximum, |&key| {
        key.into()
    });
    // Large integers, where rounding is negligible.
    check::<u32>((4e9, 8.0), f64::from(u32::MAX), |&key| key.into());
    check::<u64>((1e12, 0.05), u64::MAX as f64, |&key| key as f64);
}

#[test]
fn pareto_keys_are_rounded_at_both_ends_of_the_range() {
    for minimum in [0.5_f64, 1.0, 2.25] {
        let cumulative = |value: f64| 1.0 - minimum / value.max(minimum);
        let first = minimum.round() as u64;
        let keys = pareto(minimum, 1.0, COUNT, 6).unwrap();
        let weights = rounded_weights(first, 12, cumulative);
        assert_frequencies(&grouped(keys, 12), first, &weights);
    }
    // Four keys are left. The largest one also receives the values that round down to it.
    let minimum = f64::from(u32::MAX) - 3.0;
    let shape = 1.5e9;
    let cumulative = |value: f64| -(-shape * (value.max(minimum) / minimum).ln()).exp_m1();
    let keys = pareto::<u32>(minimum, shape, COUNT, 7).unwrap();
    let encodings: Vec<u64> = keys.into_iter().map(u64::from).collect();
    let first = u64::from(u32::MAX) - 3;
    let mut weights = rounded_weights(first, u64::from(u32::MAX), cumulative);
    weights.pop();
    assert_frequencies(&encodings, first, &weights);
}

#[test]
fn narrow_pareto_float_keys_are_not_biased() {
    // The spacing of the floats is 2^-52 from 1 to 2, so a float covers 1 / scale deviations.
    for minimum in [1.0_f64, 1.5] {
        let scale = 3.0;
        let shape = minimum / (scale * f64::EPSILON);
        let keys = pareto::<f64>(minimum, shape, COUNT, 8).unwrap();
        let first = minimum.to_bits();
        let steps: Vec<u64> = keys.iter().map(|key| key.to_bits() - first).collect();
        let cumulative = |value: f64| -(-value.max(0.0) / scale).exp_m1();
        assert_frequencies(&grouped(steps, 12), 0, &rounded_weights(0, 12, cumulative));
    }
}

#[test]
fn narrow_pareto_range_below_the_largest_float_is_supported() {
    // Only two keys are left. The logarithms of both bounds round to the same float.
    let minimum = f64::MAX.next_down();
    let shape = 1e16;
    let rate = shape * ((f64::MAX - minimum) / minimum);
    let keys = pareto::<f64>(minimum, shape, COUNT, 12).unwrap();
    let steps: Vec<u64> = keys
        .iter()
        .map(|key| key.to_bits() - minimum.to_bits())
        .collect();
    let below = |spacings: f64| -(-rate * spacings).exp_m1();
    assert_frequencies(&steps, 0, &[below(0.5), below(1.5) - below(0.5)]);

    assert_eq!(pareto::<f64>(minimum, 1e20, 3, 1).unwrap(), [minimum; 3]);
    assert!(pareto::<f64>(minimum, 1e15, 3, 1).is_err());
}

#[test]
fn zipf_frequencies_are_exact() {
    for exponent in [0.01, 0.5, 1.0, 1.5, 3.0] {
        for ranks in [1_u64, 2, 3, 4, 7, 8, 9, 40] {
            let weights: Vec<f64> = (1..=ranks)
                .map(|rank| (rank as f64).powf(-exponent))
                .collect();
            // Group the rare last ranks of the steep distributions.
            let last = if exponent > 2.0 { ranks.min(12) } else { ranks };
            let (head, tail) = weights.split_at(last as usize);
            let mut grouped_weights = head.to_vec();
            if !tail.is_empty() {
                grouped_weights.push(tail.iter().sum());
            }
            let keys = zipf(ranks, exponent, COUNT, 9).unwrap();
            assert!(keys.iter().all(|key| (1..=ranks).contains(key)));
            if ranks > 1 {
                assert_frequencies(&grouped(keys, last), 1, &grouped_weights);
            }
        }
    }
    // All ranks of one million, grouped by octave.
    let ranks = 1_000_000_u64;
    let mut weights = vec![0.0; 20];
    for rank in 1..=ranks {
        weights[rank.ilog2() as usize] += 1.0 / rank as f64;
    }
    let keys = zipf::<u64>(ranks, 1.0, COUNT, 10).unwrap();
    let octaves: Vec<u64> = keys.iter().map(|key| key.ilog2().into()).collect();
    assert_frequencies(&octaves, 0, &weights);
}

#[test]
fn large_zipf_ranks_use_the_whole_range() {
    let keys = zipf::<u64>(u64::MAX, 0.5, COUNT, 11).unwrap();
    let parity: Vec<u64> = keys.iter().map(|key| key & 1).collect();
    assert_frequencies(&parity, 0, &[1.0; 2]);
    let scaled = keys
        .iter()
        .map(|&key| key as f64 / u64::MAX as f64)
        .collect();
    // The sum of 1/sqrt(k) is close to 2 sqrt(k).
    assert_distribution(scaled, f64::sqrt);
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
    fn check_type<K: GeneratedKey>() {
        check(|count, seed| exponential::<K>(1e6, count, seed));
        check(|count, seed| pareto::<K>(1.0, 1.0, count, seed));
        check(|count, seed| zipf::<K>(1_000, 1.0, count, seed));
    }
    check_type::<u32>();
    check_type::<u64>();
    check_type::<i32>();
    check_type::<i64>();
    check_type::<f32>();
    check_type::<f64>();
}

#[test]
fn extreme_parameters_give_valid_keys() {
    // The whole mass is on one key.
    assert_eq!(exponential::<u32>(f64::MIN_POSITIVE, 3, 1).unwrap(), [0; 3]);
    assert_eq!(pareto::<f64>(2.0, f64::MAX, 3, 1).unwrap(), [2.0; 3]);
    assert_eq!(
        zipf::<i32>(i32::MAX as u64, f64::MAX, 3, 1).unwrap(),
        [1; 3]
    );
    // The largest rank counts that each type represents.
    assert!(zipf::<f32>(1 << 24, 1.0, 10, 1).is_ok());
    assert!(zipf::<f64>(1 << 53, 1.0, 10, 1).is_ok());
    assert!(zipf::<u32>(u32::MAX.into(), f64::MIN_POSITIVE, 10, 1).is_ok());
    assert!(zipf::<i64>(i64::MAX as u64, 1.0, 10, 1).is_ok());
}

#[test]
fn invalid_parameters_are_rejected() {
    fn rejects<K: Debug>(result: Result<Vec<K>, GeneratorError>, expected: GeneratorError) {
        assert_eq!(result.map(|_| ()), Err(expected));
    }
    use GeneratorError::{InvalidRankCount, InvalidScale, InvalidShape};

    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, -0.0, 0.0] {
        rejects(exponential::<f64>(value, 1, 0), InvalidScale);
        rejects(pareto::<f64>(value, 1.0, 1, 0), InvalidScale);
        rejects(pareto::<f64>(1.0, value, 1, 0), InvalidShape);
        rejects(pareto::<u32>(1.0, value, 1, 0), InvalidShape);
        rejects(zipf::<u32>(10, value, 1, 0), InvalidShape);
    }
    rejects(exponential::<u32>(4_294_967_296.0, 1, 0), InvalidScale);
    rejects(exponential::<f32>(1e39, 1, 0), InvalidScale);
    // The minimum would round to zero, be subnormal or be above the largest key.
    rejects(pareto::<u64>(0.49, 1.0, 1, 0), InvalidScale);
    rejects(
        pareto::<f64>(f64::MIN_POSITIVE.next_down(), 1.0, 1, 0),
        InvalidScale,
    );
    rejects(pareto::<f32>(1e-39, 1.0, 1, 0), InvalidScale);
    rejects(pareto::<i32>(2_147_483_648.0, 1.0, 1, 0), InvalidScale);
    // Most values would be above the key range.
    rejects(pareto::<u32>(1.0, 0.02, 1, 0), InvalidShape);
    rejects(pareto::<u32>(4e9, 7.0, 1, 0), InvalidShape);
    // This minimum rounds to the largest key but is above it.
    for shape in [-1e11, 1e11] {
        rejects(
            pareto::<u32>(f64::from(u32::MAX) + 0.25, shape, 1, 0),
            InvalidShape,
        );
    }

    rejects(zipf::<u32>(0, 1.0, 1, 0), InvalidRankCount);
    rejects(zipf::<u32>(1 << 32, 1.0, 1, 0), InvalidRankCount);
    rejects(zipf::<i32>(1 << 31, 1.0, 1, 0), InvalidRankCount);
    rejects(zipf::<i64>(1 << 63, 1.0, 1, 0), InvalidRankCount);
    rejects(zipf::<f32>((1 << 24) + 1, 1.0, 1, 0), InvalidRankCount);
    rejects(zipf::<f64>((1 << 53) + 1, 1.0, 1, 0), InvalidRankCount);
    // Invalid parameters are reported even when no key is requested.
    rejects(zipf::<u64>(0, 1.0, 0, 0), InvalidRankCount);
}
