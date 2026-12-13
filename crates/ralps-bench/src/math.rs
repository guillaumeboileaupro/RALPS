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
    // ln m = 2 atanh((m - 1) / (m + 1))
    let logarithm = twice_small_atanh((significand - 1.0) / (significand + 1.0));
    let exponent = exponent as f64;
    exponent * LN_2_HIGH + (logarithm + exponent * LN_2_LOW)
}

/// Largest magnitude that `exp` accepts. The results at this limit are outside the normal range.
const EXP_LIMIT: f64 = 1_000.0;

/// Return ln(high / low) for positive normal numbers, also when they are close to each other.
pub fn ln_ratio(high: f64, low: f64) -> f64 {
    if (0.75..1.4).contains(&(high / low)) {
        // The sum of the halves cannot overflow.
        twice_small_atanh((high - low) / 2.0 / (high / 2.0 + low / 2.0))
    } else {
        ln(high) - ln(low)
    }
}

/// Return 2 atanh(value) for a magnitude of at most 3 - 2 sqrt(2).
fn twice_small_atanh(value: f64) -> f64 {
    debug_assert!(value.abs() < 0.172);
    // The first omitted term is below 2^-57 of the result.
    let square = value * value;
    let series = (0..=10).rev().fold(0.0, |sum, index| {
        sum * square + 1.0 / f64::from(2 * index + 1)
    });
    2.0 * value * series
}

/// Exponential function.
///
/// A result above the largest finite number is infinite. A result below the normal range is not
/// precise and can be zero.
pub fn exp(value: f64) -> f64 {
    if value.is_nan() {
        return value;
    }
    if value > EXP_LIMIT {
        return f64::INFINITY;
    }
    if value < -EXP_LIMIT {
        return 0.0;
    }
    let exponent = (value / LN_2).round();
    let rest = (value - exponent * LN_2_HIGH) - exponent * LN_2_LOW;
    let series = 1.0 + small_exp_minus_one(rest);
    // Two factors, because the exponent of the largest results does not fit in one.
    let exponent = exponent as i64;
    let half = exponent / 2;
    series * power_of_two(half) * power_of_two(exponent - half)
}

/// Return exp(value) - 1 without loss of precision near zero. The magnitude is at most ln(2) / 2.
pub fn small_exp_minus_one(value: f64) -> f64 {
    debug_assert!(value.abs() < 0.35);
    // Taylor series. The first omitted term is below 2^-57 of exp(value).
    let sum = (2..=13)
        .rev()
        .fold(1.0, |sum, index| 1.0 + value * sum / f64::from(index));
    value * sum
}

/// Return 2^exponent for the exponent of a normal number.
fn power_of_two(exponent: i64) -> f64 {
    f64::from_bits(((exponent + EXPONENT_BIAS) as u64) << FRACTION_BITS)
}

#[cfg(test)]
mod tests {
    use super::{exp, ln, ln_ratio, small_exp_minus_one, EXP_LIMIT};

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
    fn logarithm_of_a_ratio_is_precise_for_close_numbers() {
        for low in [1.0, 3.0, 1e300, f64::MAX / 1.5] {
            assert_eq!(ln_ratio(low, low), 0.0);
            for difference in [1e-15, 1e-9, 0.01, 0.2, 0.39, 0.41] {
                let high = low * (1.0 + difference);
                let expected = ((high - low) / low).ln_1p();
                // The difference of two logarithms near 700 has an error of about 1e-13.
                let tolerance = if difference > 0.4 { 1e-12 } else { 1e-15 };
                assert!((ln_ratio(high, low) / expected - 1.0).abs() < tolerance);
                assert!((ln_ratio(low, high) / expected + 1.0).abs() < 1e-12);
            }
        }
        // The ratio overflows here.
        let expected = f64::MAX.ln() - f64::MIN_POSITIVE.ln();
        assert!((ln_ratio(f64::MAX, f64::MIN_POSITIVE) / expected - 1.0).abs() < 1e-15);
    }

    #[test]
    fn small_exponential_agrees_with_the_standard_library() {
        assert_eq!(small_exp_minus_one(0.0), 0.0);
        let mut value = 1e-300_f64;
        while value < 0.34 {
            for value in [value, -value] {
                let expected = value.exp_m1();
                assert!(
                    units(small_exp_minus_one(value), expected) <= 2.0,
                    "{value}"
                );
            }
            value *= 1.01;
        }
    }

    #[test]
    fn exponential_agrees_with_the_standard_library() {
        assert_eq!(exp(0.0), 1.0);
        assert_eq!(exp(EXP_LIMIT), f64::INFINITY);
        assert_eq!(exp(-EXP_LIMIT), 0.0);
        assert_eq!(exp(f64::MAX), f64::INFINITY);
        assert_eq!(exp(f64::MIN), 0.0);
        assert!(exp(f64::NAN).is_nan());
        let steps = 1_000_000;
        let (low, high) = (f64::MIN_POSITIVE.ln(), 709.78);
        for step in 0..=steps {
            let value = low + (high - low) * f64::from(step) / f64::from(steps);
            assert!(units(exp(value), value.exp()) <= 2.0, "{value}");
        }
    }
}
