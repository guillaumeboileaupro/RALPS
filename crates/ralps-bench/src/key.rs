use ralps_core::SortKey;

use crate::random::SplitMix64;
use crate::uniform::{log_uniform_float, log_uniform_integer};

mod sealed {
    use crate::random::SplitMix64;

    /// Sampling operations that only this crate can call. The bounds are already validated.
    pub trait Sealed: Sized {
        /// Rust name of the type.
        const NAME: &'static str;

        /// Append the original bits in little-endian order.
        fn append_bytes(self, bytes: &mut Vec<u8>);

        fn is_finite_key(&self) -> bool;

        /// True for positive integers and positive normal floats.
        fn has_logarithm(self) -> bool;

        /// Distance between the lowest and the highest finite key. It is infinite for `f64`.
        fn real_width() -> f64;

        /// Highest finite key.
        fn real_maximum() -> f64;

        /// Smallest value that rounds to a key with a logarithm.
        fn positive_limit() -> f64;

        /// Round to the nearest key. Return `None` for NaN and when no finite key is near enough.
        fn from_real(value: f64) -> Option<Self>;

        /// Convert without rounding. Return `None` above the integers that this type holds without gap.
        fn from_integer(value: u64) -> Option<Self>;

        fn sample_uniform(random: &mut SplitMix64, low: Self, high: Self) -> Self;

        fn sample_log_uniform(random: &mut SplitMix64, low: Self, high: Self) -> Self;
    }
}

/// A supported key type that the generators can produce. The trait is sealed.
pub trait GeneratedKey: SortKey + sealed::Sealed {}

macro_rules! impl_integer {
    ($($key:ty),*) => {$(
        impl sealed::Sealed for $key {
            const NAME: &'static str = stringify!($key);

            fn append_bytes(self, bytes: &mut Vec<u8>) {
                bytes.extend_from_slice(&self.to_le_bytes());
            }

            fn is_finite_key(&self) -> bool {
                true
            }

            fn has_logarithm(self) -> bool {
                self > 0
            }

            fn real_width() -> f64 {
                <$key>::MAX as f64 - <$key>::MIN as f64
            }

            fn real_maximum() -> f64 {
                <$key>::MAX as f64
            }

            fn positive_limit() -> f64 {
                0.5
            }

            fn from_real(value: f64) -> Option<Self> {
                let rounded = value.round();
                // The maximum plus one is a power of two, so this limit is exact for 64-bit keys too.
                let is_key = rounded >= <$key>::MIN as f64 && rounded < <$key>::MAX as f64 + 1.0;
                is_key.then_some(rounded as Self)
            }

            fn from_integer(value: u64) -> Option<Self> {
                Self::try_from(value).ok()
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
            const NAME: &'static str = stringify!($key);

            fn append_bytes(self, bytes: &mut Vec<u8>) {
                bytes.extend_from_slice(&self.to_le_bytes());
            }

            fn is_finite_key(&self) -> bool {
                self.is_finite()
            }

            fn has_logarithm(self) -> bool {
                self.is_normal() && self > 0.0
            }

            fn real_width() -> f64 {
                f64::from(Self::MAX) - f64::from(Self::MIN)
            }

            fn real_maximum() -> f64 {
                f64::from(Self::MAX)
            }

            fn positive_limit() -> f64 {
                f64::from(Self::MIN_POSITIVE)
            }

            fn from_real(value: f64) -> Option<Self> {
                let key = value as Self;
                key.is_finite().then_some(key)
            }

            fn from_integer(value: u64) -> Option<Self> {
                (value <= 1 << Self::MANTISSA_DIGITS).then_some(value as Self)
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
