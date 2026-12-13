use ralps_core::SortKey;

use crate::normal::{check_normal, normal_key};
use crate::random::{draw_key, sample, SplitMix64, WeightedChoice};
use crate::uniform::check_bounds;
use crate::{GeneratedKey, GeneratorError};

/// One normal component of a multimodal distribution.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mode {
    pub mean: f64,
    pub deviation: f64,
    /// Relative frequency of the mode. The weights of all modes do not need a sum of 1.
    pub weight: f64,
}

/// Generate `count` independent keys from a mixture of normal distributions.
///
/// Each key chooses a mode with a probability proportional to its weight, then follows the rules of
/// [`normal`](crate::normal). A value outside the key range is drawn again from the same mode, so
/// this truncation does not change the weights. Probabilities are multiples of 2^-53.
///
/// Every mode must have valid normal parameters and a positive weight. The same arguments give the
/// same bits on every platform. A smaller `count` gives a prefix.
pub fn multimodal<K: GeneratedKey>(
    modes: &[Mode],
    count: usize,
    seed: u64,
) -> Result<Vec<K>, GeneratorError> {
    if modes.is_empty() {
        return Err(GeneratorError::NothingToChoose);
    }
    for mode in modes {
        check_normal::<K>(mode.mean, mode.deviation)?;
        if mode.weight.is_nan() || mode.weight <= 0.0 {
            return Err(GeneratorError::InvalidWeight);
        }
    }
    let choice = WeightedChoice::new(modes.iter().map(|mode| mode.weight))
        .ok_or(GeneratorError::InvalidWeight)?;
    let mut random = SplitMix64::new(seed);
    Ok((0..count)
        .map(|_| {
            let mode = &modes[choice.choose(&mut random)];
            draw_key(&mut random, |random| {
                normal_key(mode.mean, mode.deviation, random)
            })
        })
        .collect())
}

/// Generate `count` independent keys, each chosen uniformly from `values`.
///
/// The result has at most `values.len()` distinct keys. A value that occurs twice in `values` is twice
/// as frequent. Original bits are kept, so `values` can contain NaNs, infinities and both zeros.
///
/// Use another generator to build `values`, with another seed. The same arguments give the same bits
/// on every platform. A smaller `count` gives a prefix.
pub fn duplicates<K: SortKey>(
    values: &[K],
    count: usize,
    seed: u64,
) -> Result<Vec<K>, GeneratorError> {
    let last = last_index(values)?;
    Ok(sample(count, seed, |random| {
        Some(values[random.up_to(last) as usize])
    }))
}

/// Generate `count` independent keys in a few ranges, such as narrow clusters that are far apart.
///
/// Each key chooses one of `ranges` uniformly, then follows the rules of [`uniform`](crate::uniform)
/// between the bounds of this range, both included. Ranges can overlap. A range that occurs twice is
/// twice as frequent.
///
/// The same arguments give the same bits on every platform. A smaller `count` gives a prefix.
pub fn clusters<K: GeneratedKey>(
    ranges: &[(K, K)],
    count: usize,
    seed: u64,
) -> Result<Vec<K>, GeneratorError> {
    for &(low, high) in ranges {
        check_bounds(low, high)?;
    }
    let last = last_index(ranges)?;
    Ok(sample(count, seed, |random| {
        let (low, high) = ranges[random.up_to(last) as usize];
        Some(K::sample_uniform(random, low, high))
    }))
}

/// Return `count` copies of any key, including a NaN.
pub fn constant<K: SortKey>(key: K, count: usize) -> Vec<K> {
    vec![key; count]
}

fn last_index<T>(items: &[T]) -> Result<u64, GeneratorError> {
    let last = items.len().checked_sub(1);
    last.map(|last| last as u64)
        .ok_or(GeneratorError::NothingToChoose)
}
