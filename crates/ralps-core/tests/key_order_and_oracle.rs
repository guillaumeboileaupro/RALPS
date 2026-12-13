//! Checks R01 and R02 for the six key types against orders that do not use `SortKey`.

use std::fmt::Debug;

use ralps_core::{check_sorted, reference_sort, OracleMismatch, SortKey};

/// Map float bits to integers in the same order: flip negatives, then place positives above them.
fn float_rank_32(bits: u32) -> u32 {
    if bits >> 31 == 1 {
        !bits
    } else {
        bits | 1 << 31
    }
}

fn float_rank_64(bits: u64) -> u64 {
    if bits >> 63 == 1 {
        !bits
    } else {
        bits | 1 << 63
    }
}

/// Encodings next to each change of sign, exponent class or NaN kind, for a given format.
fn boundary_bits(exponent_bits: u32, fraction_bits: u32) -> Vec<u64> {
    let infinity = ((1_u64 << exponent_bits) - 1) << fraction_bits;
    let quiet = infinity | 1 << (fraction_bits - 1);
    let sign = 1_u64 << (exponent_bits + fraction_bits);
    let smallest_normal = 1_u64 << fraction_bits;
    let one = (infinity >> 1) & infinity;
    let centers = [0, smallest_normal, one, infinity, quiet, sign - 1];
    let mut bits: Vec<u64> = centers
        .iter()
        .flat_map(|&center| [center.saturating_sub(1), center, center + 1])
        .filter(|&value| value < sign)
        .collect();
    bits.extend(bits.clone().iter().map(|value| value | sign));
    bits
}

/// Deterministic words (SplitMix64), followed by duplicates of the first ones.
fn words(count: u64) -> Vec<u64> {
    let word = |index: u64| {
        let mut z = index.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    (1..=count).chain(1..=count / 4).map(word).collect()
}

/// Compare the key order with an independent rank, then check the sort and the oracle.
fn check_type<K: SortKey, R: Ord + Debug>(keys: Vec<K>, rank: impl Fn(K) -> R) {
    let probes = &keys[..keys.len().min(400)];
    for left in probes {
        for right in probes {
            assert_eq!(left.total_order(right), rank(*left).cmp(&rank(*right)));
            let same_bits = left.key_bits() == right.key_bits();
            assert_eq!(left.total_order(right).is_eq(), same_bits);
        }
    }
    let mut expected: Vec<R> = keys.iter().map(|&key| rank(key)).collect();
    expected.sort();
    let mut output = keys.clone();
    reference_sort(&mut output);
    assert_eq!(
        output.iter().map(|&key| rank(key)).collect::<Vec<R>>(),
        expected
    );
    assert_eq!(check_sorted(&keys, &output), Ok(()));
}

#[test]
fn integer_types_follow_numeric_order() {
    let words = || words(2_000).into_iter();
    let unsigned = [0, 1, u64::from(u32::MAX) - 1, u64::from(u32::MAX), u64::MAX];
    let signed = [
        i64::MIN,
        i64::from(i32::MIN),
        -1,
        0,
        1,
        i64::from(i32::MAX),
        i64::MAX,
    ];

    // i128 represents every key exactly, so it gives an independent numeric order.
    let all_unsigned = || unsigned.into_iter().chain(words());
    check_type(all_unsigned().map(|w| w as u32).collect(), i128::from);
    check_type(all_unsigned().collect::<Vec<u64>>(), i128::from);
    let all_signed = || signed.into_iter().chain(words().map(|w| w as i64));
    check_type(all_signed().map(|w| w as i32).collect(), i128::from);
    check_type(all_signed().collect::<Vec<i64>>(), i128::from);
}

#[test]
fn float_types_follow_total_order() {
    let singles = boundary_bits(8, 23).into_iter().chain(words(2_000));
    let keys: Vec<f32> = singles.map(|bits| f32::from_bits(bits as u32)).collect();
    check_type(keys, |key| float_rank_32(key.to_bits()));

    let doubles = boundary_bits(11, 52).into_iter().chain(words(2_000));
    let keys: Vec<f64> = doubles.map(f64::from_bits).collect();
    check_type(keys, |key| float_rank_64(key.to_bits()));
}

#[test]
fn f32_order_matches_the_rank_across_all_exponents() {
    // Visit ranks in increasing order. Each key must be strictly above the previous one.
    let mut previous: Option<f32> = None;
    for high in 0..=u32::from(u16::MAX) {
        for low in [0, 1, 0x7fff, 0x8000, 0xfffe, 0xffff] {
            let rank = high << 16 | low;
            let bits = if rank >> 31 == 1 {
                rank ^ 1 << 31
            } else {
                !rank
            };
            let key = f32::from_bits(bits);
            if let Some(previous) = previous {
                assert!(previous.total_order(&key).is_lt(), "{bits:#x}");
            }
            previous = Some(key);
        }
    }
}

#[test]
fn oracle_accepts_only_the_sorted_permutation() {
    // Every output over three values and up to four positions, for every such input.
    for length in 0..=4_u32 {
        let arrays: Vec<Vec<i32>> = (0..3_i32.pow(length))
            .map(|code| (0..length).map(|i| code / 3_i32.pow(i) % 3 - 1).collect())
            .collect();
        for input in &arrays {
            let mut expected = input.clone();
            expected.sort();
            for output in &arrays {
                assert_eq!(check_sorted(input, output).is_ok(), *output == expected);
            }
        }
    }
}

#[test]
fn oracle_reports_the_reason() {
    assert_eq!(
        check_sorted(&[1_u64, 2], &[1]),
        Err(OracleMismatch::Length {
            input: 2,
            output: 1
        })
    );
    assert_eq!(
        check_sorted(&[3_u64, 1, 2], &[1, 3, 2]),
        Err(OracleMismatch::OutOfOrder { index: 2 })
    );
    // The set of values is the same, but the multiplicities differ.
    assert_eq!(
        check_sorted(&[1_u64, 2, 2], &[1, 1, 2]),
        Err(OracleMismatch::KeysChanged)
    );
}

#[test]
fn oracle_detects_float_changes_that_equality_would_miss() {
    // -0.0 == 0.0, but the encodings differ.
    assert_eq!(
        check_sorted(&[-0.0_f64, 1.0], &[0.0, 1.0]),
        Err(OracleMismatch::KeysChanged)
    );
    assert_eq!(
        check_sorted(&[0.0_f32, -0.0], &[0.0, -0.0]),
        Err(OracleMismatch::OutOfOrder { index: 1 })
    );
    let nan = |payload: u64| f64::from_bits(f64::NAN.to_bits() | payload);
    assert_eq!(check_sorted(&[nan(1)], &[nan(1)]), Ok(()));
    assert_eq!(
        check_sorted(&[nan(1)], &[nan(2)]),
        Err(OracleMismatch::KeysChanged)
    );
}
