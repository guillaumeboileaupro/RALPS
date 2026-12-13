use ralps_core::SortKey;

use crate::random::SplitMix64;
use crate::GeneratorError;

mod sealed {
    use crate::random::SplitMix64;

    /// Sampling operations that only this crate can call. The bounds are already validated.
    pub trait Sealed: Sized {
        fn is_finite_key(&self) -> bool;

        /// True for positive integers and positive normal floats.
        fn has_logarithm(self) -> bool;

        fn sample_uniform(random: &mut SplitMix64, low: Self, high: Self) -> Self;

        fn sample_log_uniform(random: &mut SplitMix64, low: Self, high: Self) -> Self;
    }
}

/// A supported key type that the generators can produce. The trait is sealed.
pub trait GeneratedKey: SortKey + sealed::Sealed {}

/// Generate `count` independent keys with a uniform distribution from `low` to `high`.
///
/// Both bounds are included. Every integer of the range has the same probability. Floats are rounded
/// interpolations at multiples of 2^-53, so small keys of a wide range have few significant bits. Each
/// float bound receives about half of the probability of its neighbor.
///
/// The same arguments give the same bits on every platform. A smaller `count` gives a prefix.
pub fn uniform<K: GeneratedKey>(
    low: K,
    high: K,
    count: usize,
    seed: u64,
) -> Result<Vec<K>, GeneratorError> {
    check_bounds(low, high)?;
    let mut random = SplitMix64::new(seed);
    Ok((0..count)
        .map(|_| K::sample_uniform(&mut random, low, high))
        .collect())
}

/// Generate `count` independent keys with density proportional to 1/x from `low` to `high`.
///
/// Both bounds are included and must be positive. Float bounds must also be normal. The probability of
/// an integer x is exactly proportional to 1/x. The probability of a float x is proportional to its
/// spacing divided by x. All significant bits are random, also above 2^53.
///
/// The same arguments give the same bits on every platform. A smaller `count` gives a prefix.
pub fn log_uniform<K: GeneratedKey>(
    low: K,
    high: K,
    count: usize,
    seed: u64,
) -> Result<Vec<K>, GeneratorError> {
    check_bounds(low, high)?;
    if !low.has_logarithm() {
        return Err(GeneratorError::LowBoundWithoutLogarithm);
    }
    let mut random = SplitMix64::new(seed);
    Ok((0..count)
        .map(|_| K::sample_log_uniform(&mut random, low, high))
        .collect())
}

fn check_bounds<K: GeneratedKey>(low: K, high: K) -> Result<(), GeneratorError> {
    if !low.is_finite_key() || !high.is_finite_key() {
        return Err(GeneratorError::NonFiniteBound);
    }
    if low.total_order(&high).is_gt() {
        return Err(GeneratorError::ReversedBounds);
    }
    Ok(())
}

/// Sample an integer x with probability proportional to 1/x, without any logarithm.
fn log_uniform_integer(random: &mut SplitMix64, low: u64, high: u64) -> u64 {
    if high - low <= low {
        // At most one doubling: a uniform key is accepted with probability low/x, at least 1/2.
        loop {
            let key = low + random.up_to(high - low);
            if random.accept(low, key) {
                return key;
            }
        }
    }
    // Each octave [2^e, 2^(e+1)) is equally likely. A uniform key of the octave is accepted with
    // probability 2^e/x. The product 2^-e * 2^e/x is 1/x in every octave.
    let (first, last) = (low.ilog2(), high.ilog2());
    loop {
        let start = 1_u64 << (u64::from(first) + random.up_to(u64::from(last - first)));
        let key = start + random.up_to(start - 1);
        if (low..=high).contains(&key) && random.accept(start, key) {
            return key;
        }
    }
}

/// Float version of `log_uniform_integer`, on the encodings of positive normal floats.
///
/// The encodings of positive floats have the order of their values. An octave is one exponent.
fn log_uniform_float(random: &mut SplitMix64, low: u64, high: u64, fraction_bits: u32) -> u64 {
    let implicit = 1_u64 << fraction_bits;
    let exponent = |bits: u64| bits >> fraction_bits;
    let significand = |bits: u64| (bits & (implicit - 1)) | implicit;
    let encode =
        |exponent: u64, significand: u64| (exponent << fraction_bits) | (significand - implicit);

    let (first, last) = (exponent(low), exponent(high));
    let (smallest, largest) = (significand(low), significand(high));
    let octaves = last - first;
    if octaves == 0 || (octaves == 1 && largest <= smallest) {
        // At most one doubling. Positions count the spacing of `low`. The next exponent has twice
        // this spacing, so two positions share one float there.
        let end = ((largest + 1) << octaves) - 1;
        loop {
            let position = smallest + random.up_to(end - smallest);
            let upper = u64::from(position >= 2 * implicit);
            let key = position >> upper;
            if random.accept(smallest, key << upper) {
                return encode(first + upper, key);
            }
        }
    }
    loop {
        let exponent = first + random.up_to(octaves);
        let key = implicit + random.up_to(implicit - 1);
        let bits = encode(exponent, key);
        if (low..=high).contains(&bits) && random.accept(implicit, key) {
            return bits;
        }
    }
}

macro_rules! impl_integer {
    ($($key:ty),*) => {$(
        impl sealed::Sealed for $key {
            fn is_finite_key(&self) -> bool {
                true
            }

            fn has_logarithm(self) -> bool {
                self > 0
            }

            fn sample_uniform(random: &mut SplitMix64, low: Self, high: Self) -> Self {
                // Wrapping arithmetic gives the exact distance for signed ranges too.
                let distance = (high as u64).wrapping_sub(low as u64);
                (low as u64).wrapping_add(random.up_to(distance)) as Self
            }

            fn sample_log_uniform(random: &mut SplitMix64, low: Self, high: Self) -> Self {
                log_uniform_integer(random, low as u64, high as u64) as Self
            }
        }

        impl GeneratedKey for $key {}
    )*};
}

macro_rules! impl_float {
    ($key:ty, $bits:ty) => {
        impl sealed::Sealed for $key {
            fn is_finite_key(&self) -> bool {
                self.is_finite()
            }

            fn has_logarithm(self) -> bool {
                self.is_normal() && self > 0.0
            }

            fn sample_uniform(random: &mut SplitMix64, low: Self, high: Self) -> Self {
                let (low, high) = (f64::from(low), f64::from(high));
                let position = random.unit();
                let distance = high - low;
                let key = if distance.is_finite() {
                    // Two rounded products would bias narrow ranges.
                    low + distance * position
                } else {
                    low * (1.0 - position) + high * position
                };
                // Rounding can leave the range or turn a negative zero into a positive one.
                if key.total_cmp(&low).is_lt() {
                    low as Self
                } else if key.total_cmp(&high).is_gt() {
                    high as Self
                } else {
                    key as Self
                }
            }

            fn sample_log_uniform(random: &mut SplitMix64, low: Self, high: Self) -> Self {
                let (low, high) = (u64::from(low.to_bits()), u64::from(high.to_bits()));
                let bits = log_uniform_float(random, low, high, Self::MANTISSA_DIGITS - 1);
                Self::from_bits(bits as $bits)
            }
        }

        impl GeneratedKey for $key {}
    };
}

impl_integer!(u32, u64, i32, i64);
impl_float!(f32, u32);
impl_float!(f64, u64);
