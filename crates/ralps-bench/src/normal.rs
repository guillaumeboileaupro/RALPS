use crate::math::{exp, ln};
use crate::random::{sample, SplitMix64};
use crate::{GeneratedKey, GeneratorError};

/// Generate `count` independent keys with a normal distribution, rounded to the nearest key.
///
/// The mean must round to a finite key. The standard deviation must be from 0 to the width of the key
/// range. Values outside the key range are drawn again, so the distribution is truncated to this
/// range. For example, a mean of 0 gives a half-normal distribution for unsigned keys.
///
/// Values are calculated as `f64`. Keys have at most 53 significant bits, so the low bits of large
/// 64-bit integers are zero.
///
/// The same arguments give the same bits on every platform. A smaller `count` gives a prefix.
pub fn normal<K: GeneratedKey>(
    mean: f64,
    deviation: f64,
    count: usize,
    seed: u64,
) -> Result<Vec<K>, GeneratorError> {
    check_normal::<K>(mean, deviation)?;
    Ok(sample(count, seed, |random| {
        normal_key(mean, deviation, random)
    }))
}

/// Check the parameters of a normal distribution for this key type.
pub fn check_normal<K: GeneratedKey>(mean: f64, deviation: f64) -> Result<(), GeneratorError> {
    if K::from_real(mean).is_none() {
        return Err(GeneratorError::CenterOutsideKeyRange);
    }
    check_deviation(deviation, K::real_width())
}

/// Draw one normal value. Return `None` when it is outside the key range.
pub fn normal_key<K: GeneratedKey>(
    mean: f64,
    deviation: f64,
    random: &mut SplitMix64,
) -> Option<K> {
    K::from_real(scaled_value(mean, deviation, standard_normal(random)))
}

/// Generate `count` independent positive keys whose logarithm has a normal distribution.
///
/// `log_mean` and `log_deviation` describe the natural logarithm of the keys, so the median key is
/// exp(`log_mean`). This median must round to a positive key, which must be normal for floats. The
/// deviation must be from 0 to the width of the positive key range in the logarithmic scale.
///
/// Values that do not round to a positive key are drawn again. The precision and reproducibility
/// rules of [`normal`] apply.
pub fn log_normal<K: GeneratedKey>(
    log_mean: f64,
    log_deviation: f64,
    count: usize,
    seed: u64,
) -> Result<Vec<K>, GeneratorError> {
    // The conversion alone decides at both ends of the range, so that rounding is the same everywhere.
    let positive_key = |logarithm| K::from_real(exp(logarithm)).filter(|key| key.has_logarithm());
    if positive_key(log_mean).is_none() {
        return Err(GeneratorError::CenterOutsideKeyRange);
    }
    let width = ln(K::real_maximum()) - ln(K::positive_limit());
    check_deviation(log_deviation, width)?;
    Ok(sample(count, seed, |random| {
        positive_key(log_mean + log_deviation * standard_normal(random))
    }))
}

/// This limit and a valid center keep at least a third of the values in the key range.
fn check_deviation(deviation: f64, width: f64) -> Result<(), GeneratorError> {
    if deviation.is_finite() && (0.0..=width).contains(&deviation) {
        Ok(())
    } else {
        Err(GeneratorError::InvalidDeviation)
    }
}

/// Return `mean + deviation * gaussian`. It overflows only when the result is outside the `f64` range.
fn scaled_value(mean: f64, deviation: f64, gaussian: f64) -> f64 {
    let offset = deviation * gaussian;
    if offset.is_finite() {
        return mean + offset;
    }
    // Standard values are below 12.1, because the smallest square of the polar method is 2^-104.
    const SCALE: f64 = 16.0;
    (mean / SCALE + deviation / SCALE * gaussian) * SCALE
}

/// Marsaglia polar method. The second value of each pair is not used.
fn standard_normal(random: &mut SplitMix64) -> f64 {
    loop {
        let x = 2.0 * random.unit() - 1.0;
        let y = 2.0 * random.unit() - 1.0;
        let square = x * x + y * y;
        if square > 0.0 && square < 1.0 {
            return x * (-2.0 * ln(square) / square).sqrt();
        }
    }
}
