use std::f64::consts::LN_2;

use crate::math::{exp, ln, ln_ratio, small_exp_minus_one};
use crate::random::{sample, SplitMix64};
use crate::{GeneratedKey, GeneratorError};

/// Generate `count` independent keys with an exponential distribution, rounded to the nearest key.
///
/// The mean must be positive and at most the largest key. Values above the key range are drawn again.
///
/// Values are calculated as `f64`, so keys have at most 53 significant bits. The same arguments give
/// the same bits on every platform. A smaller `count` gives a prefix.
pub fn exponential<K: GeneratedKey>(
    mean: f64,
    count: usize,
    seed: u64,
) -> Result<Vec<K>, GeneratorError> {
    // At least 1 - 1/e of the values are in the key range.
    if !(mean > 0.0 && mean <= K::real_maximum()) {
        return Err(GeneratorError::InvalidScale);
    }
    Ok(sample(count, seed, |random| {
        K::from_real(mean * standard_exponential(random))
    }))
}

/// Generate `count` independent keys with a Pareto distribution, rounded to the nearest key.
///
/// A value is above x with probability (`minimum` / x)^`shape`. A smaller shape gives a heavier tail.
/// The minimum must round to a positive key, which must be normal for floats.
///
/// Values above the key range are drawn again. The shape must be finite and at least
/// 0.5 / ln(M / `minimum`), where M is the largest key, so the minimum must be below M. At least 39% of
/// the values are then in the key range. The precision and reproducibility rules of [`exponential`]
/// apply.
pub fn pareto<K: GeneratedKey>(
    minimum: f64,
    shape: f64,
    count: usize,
    seed: u64,
) -> Result<Vec<K>, GeneratorError> {
    if !K::from_real(minimum).is_some_and(|key| key.has_logarithm()) {
        return Err(GeneratorError::InvalidScale);
    }
    // The width is negative for a minimum that rounds down to the largest key.
    let width = ln_ratio(K::real_maximum(), minimum);
    if !(shape.is_finite() && shape > 0.0 && shape * width >= 0.5) {
        return Err(GeneratorError::InvalidShape);
    }
    Ok(sample(count, seed, |random| {
        let logarithm = standard_exponential(random) / shape;
        K::from_real(if logarithm < 0.25 {
            // One final rounding, so that narrow distributions are not biased.
            minimum + minimum * small_exp_minus_one(logarithm)
        } else {
            // The full factor can overflow when the key is valid. Its square root cannot.
            let root = exp(logarithm / 2.0);
            minimum * root * root
        })
    }))
}

/// Generate `count` independent ranks from 1 to `ranks` with a Zipf distribution.
///
/// The probability of the rank k is proportional to 1/k^`exponent`. The key is the rank itself, so the
/// smallest keys are the most frequent. The exponent must be positive and finite. The key type must
/// represent every rank, which limits `ranks` to 2^24 for `f32` and 2^53 for `f64`.
///
/// Integer ranks are exact, also above 2^53. The same arguments give the same bits on every platform.
/// A smaller `count` gives a prefix.
pub fn zipf<K: GeneratedKey>(
    ranks: u64,
    exponent: f64,
    count: usize,
    seed: u64,
) -> Result<Vec<K>, GeneratorError> {
    if ranks == 0 || K::from_integer(ranks).is_none() {
        return Err(GeneratorError::InvalidRankCount);
    }
    if !(exponent.is_finite() && exponent > 0.0) {
        return Err(GeneratorError::InvalidShape);
    }
    // The octave [2^e, 2^(e+1)) has the weight 2^(e * (1 - exponent)). A uniform rank k of the octave
    // is accepted with probability (2^e / k)^exponent. The product of the weight, of 2^-e and of this
    // probability is 1/k^exponent in every octave.
    let mut total = 0.0;
    let limits: Vec<f64> = (0..=ranks.ilog2())
        .map(|octave| {
            total += exp(f64::from(octave) * LN_2 * (1.0 - exponent));
            total
        })
        .collect();
    Ok(sample(count, seed, |random| {
        let position = random.unit() * total;
        let octave = limits
            .iter()
            .take_while(|&&limit| limit <= position)
            .count();
        // Rounding can give the position `total`.
        let start = 1_u64 << octave.min(limits.len() - 1);
        let rank = start + random.up_to(start - 1);
        let ratio = rank as f64 / start as f64;
        if rank > ranks || random.unit() >= exp(-exponent * ln(ratio)) {
            return None;
        }
        K::from_integer(rank)
    }))
}

/// Exponential distribution with mean 1. The largest value is 53 ln 2, about 36.7.
fn standard_exponential(random: &mut SplitMix64) -> f64 {
    // The argument is in (0, 1]. The subtraction from zero avoids a negative zero.
    0.0 - ln(1.0 - random.unit())
}
