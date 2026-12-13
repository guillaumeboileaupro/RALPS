//! Logarithm and exponential with the same bits on every platform.
//!
//! The standard functions call a system library whose last bits can differ. These versions use only
//! basic IEEE 754 operations.

use std::f64::consts::{LN_2, SQRT_2};

const FRACTION_BITS: u32 = f64::MANTISSA_DIGITS - 1;
const EXPONENT_BIAS: i64 = 1023;

/// ln 2 in two parts. The last bits of the first part are zero, so its product with an exponent is
/// exact.
const LN_2_HIGH: f64 = f64::from_bits(0x3fe6_2e42_fee0_0000);
const LN_2_LOW: f64 = 1.908_214_929_270_587_7e-10;

/// Natural logarithm of a positive normal number.
pub fn ln(value: f64) -> f64 {
    debug_assert!(value.is_normal() && value > 0.0);
    let bits = value.to_bits();
    let mut exponent = (bits >> FRACTION_BITS) as i64 - EXPONENT_BIAS;
    let mut significand = value / power_of_two(exponent);
    // Center the significand on 1, so that values near 1 do not lose precision.
    if significand > SQRT_2 {
        significand /= 2.0;
        exponent += 1;
    }
    // ln m = 2 atanh((m - 1) / (m + 1)). The first omitted term is below 2^-57 of the result.
    let ratio = (significand - 1.0) / (significand + 1.0);
    let square = ratio * ratio;
    let series = (0..=10).rev().fold(0.0, |sum, index| {
        sum * square + 1.0 / f64::from(2 * index + 1)
    });
    let exponent = exponent as f64;
    exponent * LN_2_HIGH + (2.0 * ratio * series + exponent * LN_2_LOW)
}

/// Largest magnitude that `exp` accepts. The results at this limit are outside the normal range.
pub const EXP_LIMIT: f64 = 1_000.0;

/// Exponential of a number up to `EXP_LIMIT` in magnitude.
///
/// A result above the largest finite number is infinite. A result below the normal range is not
/// precise.
pub fn exp(value: f64) -> f64 {
    debug_assert!(value.abs() <= EXP_LIMIT);
    let exponent = (value / LN_2).round();
    let rest = (value - exponent * LN_2_HIGH) - exponent * LN_2_LOW;
    // Taylor series for |rest| <= ln(2) / 2. The first omitted term is below 2^-57.
    let series = (1..=13)
        .rev()
        .fold(1.0, |sum, index| 1.0 + rest * sum / f64::from(index));
    // Two factors, because the exponent of the largest results does not fit in one.
    let exponent = exponent as i64;
    let half = exponent / 2;
    series * power_of_two(half) * power_of_two(exponent - half)
}

/// Return 2^exponent for the exponent of a normal number.
fn power_of_two(exponent: i64) -> f64 {
    f64::from_bits(((exponent + EXPONENT_BIAS) as u64) << FRACTION_BITS)
}

#[cfg(test)]
mod tests {
    use super::{exp, ln, EXP_LIMIT};

    /// Distance in units of the last place of the expected value.
    fn units(actual: f64, expected: f64) -> f64 {
        (actual - expected).abs() / (expected.abs().next_up() - expected.abs())
    }

    #[test]
    fn logarithm_agrees_with_the_standard_library() {
        assert_eq!(ln(1.0), 0.0);
        let mut value = f64::MIN_POSITIVE;
        while value < f64::MAX / 1.3 {
            assert!(units(ln(value), value.ln()) <= 2.0, "{value:e}");
            value *= 1.000_7;
        }
        for value in [
            f64::MAX,
            1.0_f64.next_up(),
            1.0_f64.next_down(),
            1.001,
            0.999,
        ] {
            assert!(units(ln(value), value.ln()) <= 2.0, "{value:e}");
        }
    }

    #[test]
    fn exponential_agrees_with_the_standard_library() {
        assert_eq!(exp(0.0), 1.0);
        assert_eq!(exp(EXP_LIMIT), f64::INFINITY);
        assert_eq!(exp(-EXP_LIMIT), 0.0);
        let steps = 1_000_000;
        let (low, high) = (f64::MIN_POSITIVE.ln(), 709.78);
        for step in 0..=steps {
            let value = low + (high - low) * f64::from(step) / f64::from(steps);
            assert!(units(exp(value), value.exp()) <= 2.0, "{value}");
        }
    }
}
