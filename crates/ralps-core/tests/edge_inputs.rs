//! Checks empty inputs, singletons and extrema for the six key types (R01 and R02).
//!
//! NaN payloads and signed zeros are outside this file.

use std::collections::BTreeSet;

use ralps_core::{check_sorted, reference_sort, OracleMismatch, SortKey};

/// Call `visit` with every arrangement of `keys` (Heap's algorithm).
fn for_each_arrangement<K: SortKey>(keys: &mut [K], size: usize, visit: &mut impl FnMut(&[K])) {
    if size <= 1 {
        return visit(keys);
    }
    for index in 0..size {
        for_each_arrangement(keys, size - 1, visit);
        let other = if size.is_multiple_of(2) { index } else { 0 };
        keys.swap(other, size - 1);
    }
}

fn bits<K: SortKey>(keys: &[K]) -> Vec<K::Bits> {
    keys.iter().map(|key| key.key_bits()).collect()
}

/// `ascending` is the literal expected result. It must not contain duplicates.
fn check_type<K: SortKey>(ascending: &[K]) {
    let mut empty: [K; 0] = [];
    reference_sort(&mut empty);
    assert_eq!(check_sorted(&empty, &empty), Ok(()));

    for &key in ascending {
        let mut single = [key];
        reference_sort(&mut single);
        assert_eq!(bits(&single), bits(&[key]));
        assert_eq!(check_sorted(&[key], &single), Ok(()));
        assert_eq!(
            check_sorted(&[key], &[]),
            Err(OracleMismatch::Length {
                input: 1,
                output: 0
            })
        );
        assert_eq!(
            check_sorted(&[], &[key]),
            Err(OracleMismatch::Length {
                input: 0,
                output: 1
            })
        );

        let constant = [key; 33];
        let mut output = constant;
        reference_sort(&mut output);
        assert_eq!(bits(&output), bits(&constant));
        assert_eq!(check_sorted(&constant, &output), Ok(()));
    }

    let expected = bits(ascending);
    let mut arrangements = BTreeSet::new();
    for_each_arrangement(&mut ascending.to_vec(), ascending.len(), &mut |input| {
        arrangements.insert(bits(input));
        let mut output = input.to_vec();
        reference_sort(&mut output);
        assert_eq!(bits(&output), expected);
        assert_eq!(check_sorted(input, &output), Ok(()));
        // Only the ascending arrangement is accepted as an output.
        assert_eq!(
            check_sorted(ascending, input).is_ok(),
            bits(input) == expected
        );
    });
    assert_eq!(arrangements.len(), (1..=ascending.len()).product::<usize>());

    // Extrema that occur twice must both remain, at each end.
    let (low, high) = (ascending[0], ascending[ascending.len() - 1]);
    let mut output = [high, low, high, low];
    reference_sort(&mut output);
    assert_eq!(bits(&output), bits(&[low, low, high, high]));
}

#[test]
fn unsigned_edge_inputs() {
    check_type(&[0, 1, 1 << 31, u32::MAX - 1, u32::MAX]);
    check_type(&[0, 1, 1 << 63, u64::MAX - 1, u64::MAX]);
}

#[test]
fn signed_edge_inputs() {
    check_type(&[i32::MIN, i32::MIN + 1, -1, 0, 1, i32::MAX]);
    check_type(&[i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX]);
}

#[test]
fn float_edge_inputs() {
    // The smallest positive subnormal has the bit pattern 1.
    let tiny = f32::from_bits(1);
    check_type(&[f32::NEG_INFINITY, f32::MIN, -f32::MIN_POSITIVE, -tiny]);
    check_type(&[-tiny, tiny, f32::MIN_POSITIVE, f32::MAX, f32::INFINITY]);

    let tiny = f64::from_bits(1);
    check_type(&[f64::NEG_INFINITY, f64::MIN, -f64::MIN_POSITIVE, -tiny]);
    check_type(&[-tiny, tiny, f64::MIN_POSITIVE, f64::MAX, f64::INFINITY]);
}
