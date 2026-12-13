//! Checks the seeded uniform and log-uniform generators (R13).
//!
//! The seeds are fixed, so the statistical tests always give the same result.

use std::fmt::Debug;

use ralps_bench::{log_uniform, uniform, GeneratedKey, GeneratorError};

const COUNT: usize = 100_000;

fn bits<K: GeneratedKey>(keys: &[K]) -> Vec<K::Bits> {
    keys.iter().map(|key| key.key_bits()).collect()
}

/// Check small integer keys against exact weights with a chi-square statistic.
fn assert_frequencies(keys: &[u64], low: u64, weights: &[f64]) {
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
fn assert_distribution(mut keys: Vec<f64>, cumulative: impl Fn(f64) -> f64) {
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

#[test]
fn sequences_match_an_independent_reference() {
    // Published SplitMix64 outputs. The full range returns the raw sequence.
    let raw = [
        6_457_827_717_110_365_317,
        3_203_168_211_198_807_973,
        9_817_491_932_198_370_423,
        4_593_380_528_125_082_431,
        16_408_922_859_458_223_821,
    ];
    assert_eq!(uniform(0, u64::MAX, 5, 1_234_567).unwrap(), raw);

    // Computed in Python with exact integers and fractions.
    assert_eq!(uniform(-7, 1_000, 4, 42).unwrap(), [740, 154, 273, 339]);
    assert_eq!(
        bits(&uniform(-1.5_f64, 2.25, 4, 42).unwrap()),
        [
            0x3ff4_7e6f_c0f3_3b2c,
            0xbfec_cf8d_7fc4_5fc0,
            0xbfdd_22bf_1e5e_2160,
            0xbfca_c9d8_41c5_33a0
        ]
    );
    assert_eq!(
        log_uniform(3, u64::MAX, 4, 42).unwrap(),
        [163_242_875_410_739, 4_353_814, 29_501, 662_401_787_195]
    );
    assert_eq!(log_uniform(5_u32, 9, 4, 42).unwrap(), [8, 6, 5, 6]);
    assert_eq!(
        bits(&log_uniform(1e-300_f64, 1e300, 4, 42).unwrap()),
        [
            0x5e02_8efe_333b_266f,
            0x2c80_9bc5_85a2_4482,
            0x1cdc_cf63_5ee9_e9e2,
            0x4eb3_4747_24a7_75b1
        ]
    );
    assert_eq!(
        bits(&log_uniform(1.5_f64, 2.5, 4, 42).unwrap()),
        [
            0x4001_eeb9_9131_7f5c,
            0x3ffc_7526_7571_30fa,
            0x3ff8_9bc5_85a2_4482,
            0x3ffb_7e96_71c4_5377
        ]
    );
    assert_eq!(
        bits(&log_uniform(1.0_f32, 1_000.0, 4, 42).unwrap()),
        [0x4314_77f1, 0x4104_de2c, 0x40e6_7b1a, 0x429a_3a39]
    );
}

#[test]
fn keys_stay_in_range_and_depend_only_on_the_arguments() {
    type Generator<K> = fn(K, K, usize, u64) -> Result<Vec<K>, GeneratorError>;

    fn check<K: GeneratedKey>(generate: Generator<K>, low: K, high: K) {
        let keys = generate(low, high, 2_000, 7).unwrap();
        assert_eq!(keys.len(), 2_000);
        for key in &keys {
            assert!(low.total_order(key).is_le(), "{key:?} < {low:?}");
            assert!(key.total_order(&high).is_le(), "{key:?} > {high:?}");
        }
        assert_eq!(bits(&generate(low, high, 2_000, 7).unwrap()), bits(&keys));
        assert_eq!(
            bits(&generate(low, high, 10, 7).unwrap()),
            bits(&keys[..10])
        );
        assert!(generate(low, high, 0, 7).unwrap().is_empty());
        let is_constant = low.total_order(&high).is_eq();
        let other = generate(low, high, 2_000, 8).unwrap();
        assert_eq!(bits(&other) == bits(&keys), is_constant);
    }

    check(uniform, 0_u32, u32::MAX);
    check(uniform, u64::MAX - 1, u64::MAX);
    check(uniform, i32::MIN, i32::MAX);
    check(uniform, i64::MIN, i64::MAX);
    check(uniform, i64::MIN, i64::MIN + 3);
    check(uniform, f32::MIN, f32::MAX);
    check(uniform, f64::MIN, f64::MAX);
    check(uniform, -1.0_f64, -0.0);
    check(uniform, -0.0_f32, 1.0);
    check(uniform, 1.0_f64, 1.0_f64.next_up());

    check(log_uniform, 1_u32, u32::MAX);
    check(log_uniform, 1_u64, u64::MAX);
    check(log_uniform, u64::MAX - 1, u64::MAX);
    check(log_uniform, 1_i32, i32::MAX);
    check(log_uniform, 1_i64, i64::MAX);
    check(log_uniform, f32::MIN_POSITIVE, f32::MAX);
    check(log_uniform, f64::MIN_POSITIVE, f64::MAX);
    check(log_uniform, 2.0_f64.next_down(), 2.0);
    check(log_uniform, 3.0_f32, 6.0_f32.next_up());

    for key in [0.1_f64, -0.0, f64::MAX, f64::MIN, f64::from_bits(1)] {
        check(uniform, key, key);
    }
    check(log_uniform, 0.1_f64, 0.1);
    check(log_uniform, 1_u64, 1);
    check(log_uniform, f32::MAX, f32::MAX);
}

#[test]
fn integer_frequencies_are_exact() {
    for (low, high) in [(0, 1), (0, 6), (100, 162)] {
        let weights = vec![1.0; usize::try_from(high - low + 1).unwrap()];
        assert_frequencies(&uniform(low, high, COUNT, 1).unwrap(), low, &weights);
    }
    let signed = uniform(-3_i64, 3, COUNT, 2).unwrap();
    let shifted: Vec<u64> = signed.iter().map(|&key| (key + 3) as u64).collect();
    assert_frequencies(&shifted, 0, &[1.0; 7]);

    // Scaling 2^64 values to 3 * 2^62 keys without rejection makes multiples of 3 twice as likely.
    let wide = uniform(0, 3 * (1_u64 << 62) - 1, COUNT, 2).unwrap();
    let remainders: Vec<u64> = wide.iter().map(|key| key % 3).collect();
    assert_frequencies(&remainders, 0, &[1.0; 3]);

    // Narrow ranges, ranges that start or end inside an octave, and the limit of one doubling.
    for (low, high) in [
        (1, 2),
        (1, 3),
        (5, 9),
        (5, 10),
        (5, 11),
        (7, 8),
        (6, 40),
        (1, 64),
    ] {
        let weights: Vec<f64> = (low..=high).map(|key| 1.0 / key as f64).collect();
        assert_frequencies(&log_uniform(low, high, COUNT, 3).unwrap(), low, &weights);
    }
}

#[test]
fn float_keys_follow_the_continuous_distributions() {
    for (low, high) in [(0.0, 1.0), (-1.5, 2.25), (-1e300, 1e300)] {
        let keys = uniform(low, high, COUNT, 4).unwrap();
        assert_distribution(keys, |key| key / (high - low) - low / (high - low));
    }
    for (low, high) in [
        (1.0, 1_000.0),
        (1e-300, 1e300),
        (1.5, 1.75),
        (1.5, 2.5),
        (1.5, 3.0),
        (1.5, 3.5),
    ] {
        let keys = log_uniform(low, high, COUNT, 5).unwrap();
        assert_distribution(keys, |key| (key.ln() - low.ln()) / (high.ln() - low.ln()));
    }
    let keys = log_uniform(1e-30_f32, 1e30, COUNT, 6).unwrap();
    let keys = keys.into_iter().map(f64::from).collect();
    assert_distribution(keys, |key| {
        (key.ln() + 30.0 * 10_f64.ln()) / (60.0 * 10_f64.ln())
    });
}

#[test]
fn narrow_float_ranges_are_not_biased() {
    // Rounding to the nearest float gives each bound half of the probability of an inner key.
    fn check<K: GeneratedKey<Bits = B>, B: Into<u64>>(low: K, high: K, weights: &[f64]) {
        let keys = uniform(low, high, COUNT, 7).unwrap();
        let first = low.key_bits().into();
        let encodings: Vec<u64> = keys.iter().map(|key| key.key_bits().into()).collect();
        assert_frequencies(&encodings, first, weights);
    }
    for low in [1.0_f64, 1.1, 1e300, f64::MIN_POSITIVE] {
        check(low, low.next_up(), &[1.0; 2]);
        check(
            low,
            f64::from_bits(low.to_bits() + 3),
            &[0.5, 1.0, 1.0, 0.5],
        );
    }
    check(1.1_f32, 1.1_f32.next_up(), &[1.0; 2]);
}

#[test]
fn large_keys_have_random_low_bits() {
    // A generator based on f64 would leave at least ten low bits at zero here.
    let parity = |keys: Vec<u64>| keys.into_iter().map(|key| key & 1).collect::<Vec<_>>();
    let low = 1_u64 << 63;
    let keys = log_uniform(low, u64::MAX, COUNT, 9).unwrap();
    assert_frequencies(&parity(keys), 0, &[1.0; 2]);
    let keys = uniform(low, u64::MAX, COUNT, 9).unwrap();
    assert_frequencies(&parity(keys), 0, &[1.0; 2]);
    let keys = log_uniform(1e-300_f64, 1e300, COUNT, 9).unwrap();
    assert_frequencies(&parity(bits(&keys)), 0, &[1.0; 2]);
}

#[test]
fn invalid_bounds_are_rejected() {
    fn rejects<K: Debug>(result: Result<Vec<K>, GeneratorError>, expected: GeneratorError) {
        assert_eq!(result.map(|_| ()), Err(expected));
    }
    use GeneratorError::{LowBoundWithoutLogarithm, NonFiniteBound, ReversedBounds};

    for bound in [f64::NAN, -f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (low, high) in [(bound, 1.0), (1.0, bound), (bound, bound)] {
            rejects(uniform(low, high, 1, 0), NonFiniteBound);
            rejects(log_uniform(low, high, 1, 0), NonFiniteBound);
        }
    }
    rejects(uniform(2_u32, 1, 1, 0), ReversedBounds);
    rejects(uniform(0.0_f32, -0.0, 1, 0), ReversedBounds);
    rejects(log_uniform(2_i64, 1, 1, 0), ReversedBounds);
    rejects(log_uniform(0_u64, 1, 1, 0), LowBoundWithoutLogarithm);
    rejects(log_uniform(-1_i32, 1, 1, 0), LowBoundWithoutLogarithm);
    for low in [
        -1.0,
        -0.0,
        0.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE.next_down(),
    ] {
        rejects(log_uniform(low, 1.0, 1, 0), LowBoundWithoutLogarithm);
    }
    // Invalid bounds are reported even when no key is requested.
    rejects(uniform(2_u64, 1, 0, 0), ReversedBounds);
}
