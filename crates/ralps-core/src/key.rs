use std::cmp::Ordering;
use std::fmt::Debug;
use std::num::FpCategory;

use crate::grid::{interpolate_float, interpolate_integer};
use crate::Region;

mod sealed {
    /// Operations that only this crate can call.
    pub trait Sealed: Sized {
        /// Interpolate between the magnitudes of two nonzero finite keys of the same sign.
        ///
        /// `near` has the smaller magnitude. The result has the sign of both keys.
        fn linear_magnitude(near: Self, far: Self, index: usize, intervals: usize) -> Self;
    }
}

/// A supported key type with the total order of METHOD.md, R01.
///
/// Two keys are equal in this order exactly when they have the same bits. A multiset of keys
/// therefore has one sorted sequence. The trait is sealed, so other types are rejected:
///
/// ```compile_fail
/// ralps_core::reference_sort(&mut [2_u8, 1]);
/// ```
pub trait SortKey: Copy + Debug + Send + Sync + sealed::Sealed + 'static {
    /// Unsigned integer that holds the exact encoding of a key.
    type Bits: Copy + Debug + Ord + Send + Sync + 'static;

    /// Compare in ascending order. Floating-point keys use `total_cmp`.
    fn total_order(&self, other: &Self) -> Ordering;

    /// Return the original encoding, including NaN payloads and the sign of zero.
    fn key_bits(self) -> Self::Bits;

    /// Return the ordered region of the key. A smaller region contains only smaller keys.
    fn region(self) -> Region;
}

fn integer_region<T: Default + Ord>(key: T) -> Region {
    match key.cmp(&T::default()) {
        Ordering::Less => Region::Negative,
        Ordering::Equal => Region::Zero,
        Ordering::Greater => Region::Positive,
    }
}

fn float_region(category: FpCategory, is_negative: bool) -> Region {
    match (category, is_negative) {
        (FpCategory::Nan, true) => Region::NegativeNan,
        (FpCategory::Nan, false) => Region::PositiveNan,
        (FpCategory::Infinite, true) => Region::NegativeInfinity,
        (FpCategory::Infinite, false) => Region::PositiveInfinity,
        (FpCategory::Zero, _) => Region::Zero,
        (FpCategory::Subnormal | FpCategory::Normal, true) => Region::Negative,
        (FpCategory::Subnormal | FpCategory::Normal, false) => Region::Positive,
    }
}

macro_rules! impl_sort_key {
    ($key:ty, $bits:ty, $order:path, $to_bits:expr, $region:expr, $linear:expr) => {
        impl sealed::Sealed for $key {
            fn linear_magnitude(near: Self, far: Self, index: usize, intervals: usize) -> Self {
                $linear(near, far, index, intervals)
            }
        }

        impl SortKey for $key {
            type Bits = $bits;

            fn total_order(&self, other: &Self) -> Ordering {
                $order(self, other)
            }

            fn key_bits(self) -> $bits {
                $to_bits(self)
            }

            fn region(self) -> Region {
                $region(self)
            }
        }
    };
}

macro_rules! unsigned_linear {
    ($key:ty) => {
        |near: $key, far: $key, index, intervals| {
            interpolate_integer(u64::from(near), u64::from(far), index, intervals) as $key
        }
    };
}

macro_rules! signed_linear {
    ($key:ty) => {
        |near: $key, far: $key, index, intervals| {
            let (low, high) = (near.unsigned_abs(), far.unsigned_abs());
            let magnitude = interpolate_integer(u64::from(low), u64::from(high), index, intervals);
            // The magnitude of the signed minimum wraps to the minimum, which is its own negation.
            let key = magnitude as $key;
            if near < 0 {
                key.wrapping_neg()
            } else {
                key
            }
        }
    };
}

macro_rules! float_linear {
    ($key:ty) => {
        |near: $key, far: $key, index, intervals| {
            let (low, high) = (f64::from(near.abs()), f64::from(far.abs()));
            (interpolate_float(low, high, index, intervals) as $key).copysign(near)
        }
    };
}

impl_sort_key!(
    u32,
    u32,
    Ord::cmp,
    |key| key,
    integer_region,
    unsigned_linear!(u32)
);
impl_sort_key!(
    u64,
    u64,
    Ord::cmp,
    |key| key,
    integer_region,
    unsigned_linear!(u64)
);
impl_sort_key!(
    i32,
    u32,
    Ord::cmp,
    |key| key as u32,
    integer_region,
    signed_linear!(i32)
);
impl_sort_key!(
    i64,
    u64,
    Ord::cmp,
    |key| key as u64,
    integer_region,
    signed_linear!(i64)
);
impl_sort_key!(
    f32,
    u32,
    f32::total_cmp,
    f32::to_bits,
    |key: f32| float_region(key.classify(), key.is_sign_negative()),
    float_linear!(f32)
);
impl_sort_key!(
    f64,
    u64,
    f64::total_cmp,
    f64::to_bits,
    |key: f64| float_region(key.classify(), key.is_sign_negative()),
    float_linear!(f64)
);
