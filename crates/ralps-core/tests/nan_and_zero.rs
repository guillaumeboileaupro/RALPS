//! Checks NaN payloads and signed zeros for `f32` and `f64` (R01 and R02).
//!
//! Expected results are literal bit patterns or integer orders, never float comparisons.

use ralps_core::{check_sorted, reference_sort, OracleMismatch, SortKey};

/// Every group of METHOD.md, Section 2, that contains a NaN or a zero, in ascending order.
const ASCENDING_32: [u32; 8] = [
    0xffff_ffff, // negative quiet NaN, largest payload
    0xffc0_0000, // negative quiet NaN, smallest payload
    0xffbf_ffff, // negative signaling NaN, largest payload
    0x8000_0000, // negative zero
    0x0000_0000, // positive zero
    0x7f80_0001, // positive signaling NaN, smallest payload
    0x7fc0_0000, // positive quiet NaN, smallest payload
    0x7fff_ffff, // positive quiet NaN, largest payload
];

const ASCENDING_64: [u64; 8] = [
    0xffff_ffff_ffff_ffff,
    0xfff8_0000_0000_0000,
    0xfff7_ffff_ffff_ffff,
    0x8000_0000_0000_0000,
    0x0000_0000_0000_0000,
    0x7ff0_0000_0000_0001,
    0x7ff8_0000_0000_0000,
    0x7fff_ffff_ffff_ffff,
];

fn bits<K: SortKey>(keys: &[K]) -> Vec<K::Bits> {
    keys.iter().map(|key| key.key_bits()).collect()
}

fn sorted<K: SortKey>(input: &[K]) -> Vec<K> {
    let mut output = input.to_vec();
    reference_sort(&mut output);
    assert_eq!(check_sorted(input, &output), Ok(()));
    output
}

/// Sort every sequence of three keys, including repeated keys, and compare with the sorted indices.
fn check_triples<K: SortKey>(ascending: &[K]) {
    let count = ascending.len();
    for code in 0..count.pow(3) {
        let mut indices = [code % count, code / count % count, code / count.pow(2)];
        let input = indices.map(|index| ascending[index]);
        indices.sort_unstable();
        let expected = indices.map(|index| ascending[index]);
        assert_eq!(bits(&sorted(&input)), bits(&expected));
    }
}

#[test]
fn special_encodings_sort_in_the_documented_order() {
    check_triples(&ASCENDING_32.map(f32::from_bits));
    check_triples(&ASCENDING_64.map(f64::from_bits));

    let reversed = |index: usize| ASCENDING_64.len() - 1 - index;
    let input: [f64; 8] =
        std::array::from_fn(|index| f64::from_bits(ASCENDING_64[reversed(index)]));
    assert_eq!(bits(&sorted(&input)), ASCENDING_64);
}

#[test]
fn any_changed_bit_is_detected() {
    for pattern in ASCENDING_32 {
        for position in 0..u32::BITS {
            let changed = f32::from_bits(pattern ^ 1 << position);
            assert_eq!(
                check_sorted(&[f32::from_bits(pattern)], &[changed]),
                Err(OracleMismatch::KeysChanged)
            );
        }
    }
    for pattern in ASCENDING_64 {
        for position in 0..u64::BITS {
            let changed = f64::from_bits(pattern ^ 1 << position);
            assert_eq!(
                check_sorted(&[f64::from_bits(pattern)], &[changed]),
                Err(OracleMismatch::KeysChanged)
            );
        }
    }
}

#[test]
fn many_distinct_payloads_are_preserved() {
    // Spread payloads over the fraction, with both signs and both NaN kinds.
    let exponent = 0x7ff0_0000_0000_0000_u64;
    let pattern = |index: u64| {
        let word = index.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        word | exponent | 1
    };
    let input: Vec<f64> = (0..5_000)
        .map(|index| f64::from_bits(pattern(index)))
        .collect();
    assert!(input.iter().all(|key| key.is_nan()));

    // Negative NaNs come first in descending bit order, then positive NaNs in ascending order.
    let (mut negative, mut positive): (Vec<u64>, Vec<u64>) = input
        .iter()
        .map(|key| key.to_bits())
        .partition(|bits| bits >> 63 == 1);
    negative.sort_unstable_by(|left, right| right.cmp(left));
    positive.sort_unstable();
    assert!(negative.len() > 1_000 && positive.len() > 1_000);
    assert_eq!(bits(&sorted(&input)), [negative, positive].concat());
}

#[test]
fn zeros_keep_their_signs_and_counts() {
    for negative_count in 0..=40 {
        // Spread the negative zeros over the input.
        let input: [f32; 40] = std::array::from_fn(|index| {
            if index * 7 % 40 < negative_count {
                -0.0
            } else {
                0.0
            }
        });
        let output = sorted(&input);
        let negative = output
            .iter()
            .take_while(|key| key.is_sign_negative())
            .count();
        assert_eq!(negative, negative_count);
        assert!(output[negative..].iter().all(|key| key.to_bits() == 0));

        // Numeric equality holds for any mixture of zeros, so only the bits show a change.
        if negative_count > 0 {
            let merged = [0.0_f32; 40];
            assert!(output
                .iter()
                .zip(&merged)
                .all(|(left, right)| left == right));
            assert_eq!(
                check_sorted(&input, &merged),
                Err(OracleMismatch::KeysChanged)
            );
        }
    }
}
