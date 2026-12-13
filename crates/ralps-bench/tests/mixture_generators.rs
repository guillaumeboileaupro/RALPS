//! Checks the multimodal, duplicates and constant generators (R13).
//!
//! The seeds are fixed, so the statistical tests always give the same result.

mod common;

use std::fmt::Debug;

use common::{assert_close, assert_distribution, assert_frequencies, bits, cumulative, COUNT};
use ralps_bench::{
    constant, duplicates, multimodal, normal, uniform, GeneratedKey, GeneratorError, Mode,
};
use ralps_core::SortKey;

fn mode(mean: f64, deviation: f64, weight: f64) -> Mode {
    Mode {
        mean,
        deviation,
        weight,
    }
}

#[test]
fn sequences_match_an_independent_reference() {
    // Computed in Python with 50 decimal digits. Every mode occurs.
    let modes = [
        mode(0.0, 1.0, 3.0),
        mode(100.0, 5.0, 1.0),
        mode(-50.0, 0.5, 3.0),
    ];
    let expected = [
        -50.382_887_178_797_546,
        -0.601_877_981_095_733_1,
        0.501_309_440_421_926_6,
        109.687_529_635_627_46,
        -50.059_568_761_860_33,
        97.004_995_209_451_86,
        -50.352_894_757_941_534,
        -50.177_099_444_287_99,
    ];
    assert_close(&multimodal(&modes, 8, 42).unwrap(), &expected);
    let modes = [mode(0.0, 10.0, 2.0), mode(1_000.0, 50.0, 1.0)];
    assert_eq!(
        multimodal::<u32>(&modes, 10, 42).unwrap(),
        [962, 19, 0, 1_069, 7, 1_031, 11, 0, 9, 1]
    );
    assert_eq!(
        duplicates(&[10_u32, 11, 12, 13, 14], 10, 42).unwrap(),
        [13, 10, 11, 11, 10, 14, 11, 14, 11, 13]
    );
}

#[test]
fn multimodal_keys_follow_the_mixture() {
    // Overlapping, separate and very unequal modes.
    let cases: [&[Mode]; 4] = [
        &[mode(5.0, 2.0, 0.1)],
        &[mode(0.0, 1.0, 1.0), mode(2.0, 1.0, 2.0)],
        &[
            mode(-1e9, 1.0, 3.0),
            mode(0.0, 1e-3, 1.0),
            mode(1e9, 1e8, 4.0),
        ],
        &[mode(1.0, 0.1, 1.0), mode(10.0, 0.1, 1e3)],
    ];
    for modes in cases {
        let total: f64 = modes.iter().map(|mode| mode.weight).sum();
        let keys = multimodal::<f64>(modes, COUNT, 1).unwrap();
        assert_distribution(keys, |key| {
            let parts = modes
                .iter()
                .map(|mode| mode.weight * cumulative((key - mode.mean) / mode.deviation));
            parts.sum::<f64>() / total
        });
    }
}

#[test]
fn mode_weights_are_exact() {
    /// Check the frequency of each mode, with modes too narrow to overlap.
    fn check(weights: &[f64]) {
        let modes: Vec<Mode> = weights
            .iter()
            .enumerate()
            .map(|(index, &weight)| mode(index as f64, 0.0, weight))
            .collect();
        let total: f64 = weights.iter().sum();
        let expected: Vec<f64> = weights.iter().map(|weight| weight / total).collect();
        let keys = multimodal::<u64>(&modes, COUNT, 2).unwrap();
        assert_frequencies(&keys, 0, &expected);
    }
    check(&[1.0; 2]);
    check(&[3.0, 1.0, 2.0, 0.5]);
    check(&[1.0; 100]);
    // Rounding would be visible if the smallest weights were not scaled.
    let smallest = f64::from_bits(1);
    check(&[smallest; 2]);
    check(&[smallest, 2.0 * smallest, smallest]);
    check(&[f64::MAX / 4.0; 3]);

    // Half of the values of the first mode are negative. Its weight does not change.
    let modes = [mode(0.0, 10.0, 1.0), mode(1e6, 10.0, 1.0)];
    let keys = multimodal::<u32>(&modes, COUNT, 3).unwrap();
    let chosen: Vec<u64> = keys.iter().map(|&key| u64::from(key > 1_000)).collect();
    assert_frequencies(&chosen, 0, &[1.0; 2]);
}

#[test]
fn duplicates_are_chosen_uniformly_and_keep_their_bits() {
    let values = uniform::<u64>(0, u64::MAX, 50, 4).unwrap();
    let keys = duplicates(&values, COUNT, 5).unwrap();
    let position = |key: &u64| values.iter().position(|value| value == key).unwrap() as u64;
    let positions: Vec<u64> = keys.iter().map(position).collect();
    assert_frequencies(&positions, 0, &[1.0; 50]);

    // A repeated value is more frequent.
    let keys = duplicates(&[1_u64, 0, 1, 2], COUNT, 6).unwrap();
    assert_frequencies(&keys, 0, &[1.0, 2.0, 1.0]);

    let special = [
        f64::NAN,
        -f64::NAN,
        f64::from_bits(0x7ff0_0000_0000_0001),
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
        f64::from_bits(1),
    ];
    let encodings = bits(&special);
    let keys = duplicates(&special, COUNT, 7).unwrap();
    let positions: Vec<u64> = bits(&keys)
        .iter()
        .map(|key| encodings.iter().position(|value| value == key).unwrap() as u64)
        .collect();
    assert_frequencies(&positions, 0, &[1.0; 8]);
}

#[test]
fn constant_keeps_every_bit() {
    fn check<K: SortKey>(key: K) {
        let keys = constant(key, 1_000);
        assert_eq!(keys.len(), 1_000);
        assert!(keys.iter().all(|other| other.key_bits() == key.key_bits()));
        assert!(constant(key, 0).is_empty());
    }
    check(u32::MAX);
    check(0_u64);
    check(i32::MIN);
    check(i64::MIN);
    check(-0.0_f32);
    check(f64::from_bits(0xfff0_0000_0000_0001));
}

#[test]
fn keys_depend_only_on_the_arguments() {
    fn check<K: SortKey>(generate: impl Fn(usize, u64) -> Result<Vec<K>, GeneratorError>) {
        let keys = generate(2_000, 7).unwrap();
        assert_eq!(keys.len(), 2_000);
        assert_eq!(bits(&generate(2_000, 7).unwrap()), bits(&keys));
        assert_eq!(bits(&generate(10, 7).unwrap()), bits(&keys[..10]));
        assert_ne!(bits(&generate(2_000, 8).unwrap()), bits(&keys));
        assert!(generate(0, 7).unwrap().is_empty());
    }
    fn check_type<K: GeneratedKey>() {
        let modes = [mode(10.0, 5.0, 1.0), mode(1e6, 1e4, 2.0)];
        check(|count, seed| multimodal::<K>(&modes, count, seed));
        let values = normal::<K>(1e6, 1e4, 20, 1).unwrap();
        check(|count, seed| duplicates(&values, count, seed));
    }
    check_type::<u32>();
    check_type::<u64>();
    check_type::<i32>();
    check_type::<i64>();
    check_type::<f32>();
    check_type::<f64>();
}

#[test]
fn invalid_parameters_are_rejected() {
    fn rejects<K: Debug>(result: Result<Vec<K>, GeneratorError>, expected: GeneratorError) {
        assert_eq!(result.map(|_| ()), Err(expected));
    }
    use GeneratorError::{CenterOutsideKeyRange, InvalidDeviation, InvalidWeight, NothingToChoose};

    rejects(multimodal::<f64>(&[], 1, 0), NothingToChoose);
    rejects(duplicates::<f64>(&[], 1, 0), NothingToChoose);
    // Invalid parameters are reported even when no key is requested.
    rejects(duplicates::<u32>(&[], 0, 0), NothingToChoose);

    // The invalid mode comes after a valid one.
    let valid = mode(0.0, 1.0, 1.0);
    for weight in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        rejects(
            multimodal::<f64>(&[valid, mode(0.0, 1.0, weight)], 1, 0),
            InvalidWeight,
        );
    }
    let heavy = mode(0.0, 1.0, f64::MAX);
    rejects(multimodal::<f64>(&[heavy, heavy], 1, 0), InvalidWeight);
    rejects(
        multimodal::<u32>(&[valid, mode(-1.0, 1.0, 1.0)], 1, 0),
        CenterOutsideKeyRange,
    );
    rejects(
        multimodal::<f64>(&[valid, mode(0.0, -1.0, 1.0)], 1, 0),
        InvalidDeviation,
    );
}
