//! Executable checks for Lemma 11 of METHOD.md: leading float bits define an almost geometric grid.

const FRACTION_BITS: u32 = 52;
const ONE_EXPONENT: u64 = 1 << FRACTION_BITS;

/// Group index from the exponent and the leading fraction bits of a positive key.
fn group(key: f64, leading_bits: u32) -> u64 {
    key.to_bits() >> (FRACTION_BITS - leading_bits)
}

fn lower_boundary(group: u64, leading_bits: u32) -> f64 {
    f64::from_bits(group << (FRACTION_BITS - leading_bits))
}

/// Exact integer significand, including the implicit leading bit of a normal key.
fn significand(key: f64) -> u64 {
    key.to_bits() % ONE_EXPONENT + ONE_EXPONENT
}

#[test]
fn normal_groups_have_the_stated_boundary_ratios() {
    let first_exponents = [f64::MIN_POSITIVE, 1.0e-200, 1.0, 1.0e200, f64::MAX / 4.0];
    for leading_bits in 0..=10 {
        let groups_per_exponent = 1_u64 << leading_bits;
        for start in first_exponents {
            let power = f64::from_bits(start.to_bits() >> FRACTION_BITS << FRACTION_BITS);
            let first = group(power, leading_bits);
            for j in 0..groups_per_exponent {
                let lower = lower_boundary(first + j, leading_bits);
                let upper = lower_boundary(first + j + 1, leading_bits);

                // The exact ratio is (N + j + 1) / (N + j), compared without rounding.
                let wraps = j + 1 == groups_per_exponent;
                let upper_significand = significand(upper) << u32::from(wraps);
                assert_eq!(
                    u128::from(upper_significand) * u128::from(groups_per_exponent + j),
                    u128::from(significand(lower)) * u128::from(groups_per_exponent + j + 1)
                );
                assert_eq!(upper >= 2.0 * power, wraps);

                // The interval is half-open and adjacent to the next group.
                assert_eq!(group(lower, leading_bits), first + j);
                assert_eq!(group(upper.next_down(), leading_bits), first + j);
                assert_eq!(group(upper, leading_bits), first + j + 1);
            }
        }
    }
}

#[test]
fn groups_preserve_key_order() {
    let keys = [
        5e-324,
        1e-310,
        f64::MIN_POSITIVE,
        0.1,
        1.0,
        1.5,
        2.0,
        1e300,
        f64::MAX,
    ];
    for leading_bits in 0..=FRACTION_BITS {
        assert!(keys.is_sorted_by_key(|&key| group(key, leading_bits)));
    }
}

#[test]
fn subnormal_groups_do_not_have_a_bounded_ratio() {
    // With k = 8, the lemma would give a ratio of at most 1 + 1/256.
    let smallest = f64::from_bits(1);
    let largest = lower_boundary(1, 8).next_down();
    assert_eq!(group(smallest, 8), group(largest, 8));
    assert!(largest / smallest > 1.0e12);
}
