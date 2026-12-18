use std::cmp::Ordering;
use std::fmt::Debug;
use std::num::FpCategory;

use crate::grid::{interpolate_float, interpolate_integer, Spacing};
use crate::Region;

mod sealed {
    use crate::grid::Spacing;

    /// Operations that only this crate can call.
    pub trait Sealed: Sized {
        /// Interpolate between the magnitudes of two nonzero finite keys of the same sign.
        ///
        /// `near` has the smaller magnitude. The result has the sign of both keys.
        fn interpolate(
            near: Self,
            far: Self,
            index: usize,
            intervals: usize,
            spacing: Spacing,
        ) -> Self;

        /// Unsigned encoding in the low bits of a `u64` whose order is the total order of the keys.
        fn to_ordered(self) -> u64;

        /// Inverse of [`Sealed::to_ordered`] for any value of the key width.
        fn from_ordered(bits: u64) -> Self;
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
    (
        $key:ty,
        $bits:ty,
        $order:path,
        $to_bits:expr,
        $region:expr,
        $interpolate:expr,
        $to_ordered:expr,
        $from_ordered:expr
    ) => {
        impl sealed::Sealed for $key {
            fn interpolate(
                near: Self,
                far: Self,
                index: usize,
                intervals: usize,
                spacing: Spacing,
            ) -> Self {
                $interpolate(near, far, index, intervals, spacing)
            }

            fn to_ordered(self) -> u64 {
                $to_ordered(self)
            }

            fn from_ordered(bits: u64) -> Self {
                $from_ordered(bits)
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

macro_rules! unsigned_interpolation {
    ($key:ty) => {
        |near: $key, far: $key, index, intervals, spacing| {
            interpolate_integer(u64::from(near), u64::from(far), index, intervals, spacing) as $key
        }
    };
}

macro_rules! signed_interpolation {
    ($key:ty) => {
        |near: $key, far: $key, index, intervals, spacing| {
            let (low, high) = (near.unsigned_abs(), far.unsigned_abs());
            let magnitude =
                interpolate_integer(u64::from(low), u64::from(high), index, intervals, spacing);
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

macro_rules! float_interpolation {
    ($key:ty) => {
        |near: $key, far: $key, index, intervals, spacing| {
            let (low, high) = (f64::from(near.abs()), f64::from(far.abs()));
            (interpolate_float(low, high, index, intervals, spacing) as $key).copysign(near)
        }
    };
}

/// Negative floats have their bits inverted, so a larger magnitude is smaller. Other floats get the
/// sign bit, so they follow every negative float. This is the order of `total_cmp`.
macro_rules! ordered_float_bits {
    ($bits:expr, $width:ty) => {{
        let bits: $width = $bits;
        let sign: $width = 1 << (<$width>::BITS - 1);
        if bits & sign != 0 {
            !bits
        } else {
            bits | sign
        }
    }};
}

macro_rules! float_bits_from_ordered {
    ($ordered:expr, $width:ty) => {{
        let ordered: $width = $ordered;
        let sign: $width = 1 << (<$width>::BITS - 1);
        if ordered & sign != 0 {
            ordered & !sign
        } else {
            !ordered
        }
    }};
}

impl_sort_key!(
    u32,
    u32,
    Ord::cmp,
    |key| key,
    integer_region,
    unsigned_interpolation!(u32),
    u64::from,
    |bits: u64| bits as u32
);
impl_sort_key!(
    u64,
    u64,
    Ord::cmp,
    |key| key,
    integer_region,
    unsigned_interpolation!(u64),
    |key: u64| key,
    |bits: u64| bits
);
impl_sort_key!(
    i32,
    u32,
    Ord::cmp,
    |key| key as u32,
    integer_region,
    signed_interpolation!(i32),
    |key: i32| u64::from(key as u32 ^ 1 << 31),
    |bits: u64| (bits as u32 ^ 1 << 31) as i32
);
impl_sort_key!(
    i64,
    u64,
    Ord::cmp,
    |key| key as u64,
    integer_region,
    signed_interpolation!(i64),
    |key: i64| key as u64 ^ 1 << 63,
    |bits: u64| (bits ^ 1 << 63) as i64
);
impl_sort_key!(
    f32,
    u32,
    f32::total_cmp,
    f32::to_bits,
    |key: f32| float_region(key.classify(), key.is_sign_negative()),
    float_interpolation!(f32),
    |key: f32| u64::from(ordered_float_bits!(key.to_bits(), u32)),
    |bits: u64| f32::from_bits(float_bits_from_ordered!(bits as u32, u32))
);
impl_sort_key!(
    f64,
    u64,
    f64::total_cmp,
    f64::to_bits,
    |key: f64| float_region(key.classify(), key.is_sign_negative()),
    float_interpolation!(f64),
    |key: f64| ordered_float_bits!(key.to_bits(), u64),
    |bits: u64| f64::from_bits(float_bits_from_ordered!(bits, u64))
);

#[cfg(test)]
mod tests {
    use super::sealed::Sealed;
    use super::SortKey;

    /// SplitMix64 bits, so that the test needs no dependency.
    fn random_bits(count: usize) -> Vec<u64> {
        let mut state = 7_u64;
        (0..count)
            .map(|_| {
                state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
                let mut value = state;
                value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
                value ^ (value >> 31)
            })
            .collect()
    }

    /// The encoding follows the total order and gives back the original bits.
    fn check<K: SortKey>(keys: &[K]) {
        for &key in keys {
            assert_eq!(
                K::from_ordered(key.to_ordered()).key_bits(),
                key.key_bits(),
                "{key:?}"
            );
        }
        for pair in keys.windows(2) {
            let order = pair[0].total_order(&pair[1]);
            assert_eq!(
                pair[0].to_ordered().cmp(&pair[1].to_ordered()),
                order,
                "{pair:?}"
            );
        }
    }

    #[test]
    fn ordered_encoding_follows_the_total_order() {
        let random = random_bits(4_000);
        let mut u32s: Vec<u32> = random.iter().map(|&bits| bits as u32).collect();
        u32s.extend([0, 1, u32::MAX]);
        check(&u32s);
        let mut u64s = random.clone();
        u64s.extend([0, 1, u64::MAX]);
        check(&u64s);
        let mut i32s: Vec<i32> = random.iter().map(|&bits| bits as i32).collect();
        i32s.extend([i32::MIN, -1, 0, 1, i32::MAX]);
        check(&i32s);
        let mut i64s: Vec<i64> = random.iter().map(|&bits| bits as i64).collect();
        i64s.extend([i64::MIN, -1, 0, 1, i64::MAX]);
        check(&i64s);
        let mut f32s: Vec<f32> = random
            .iter()
            .map(|&bits| f32::from_bits(bits as u32))
            .collect();
        f32s.extend([
            -0.0,
            0.0,
            f32::NAN,
            -f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ]);
        f32s.extend([
            f32::from_bits(1),
            f32::from_bits(0x8000_0001),
            f32::MAX,
            f32::MIN,
        ]);
        check(&f32s);
        let mut f64s: Vec<f64> = random.iter().map(|&bits| f64::from_bits(bits)).collect();
        f64s.extend([
            -0.0,
            0.0,
            f64::NAN,
            -f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ]);
        f64s.extend([
            f64::from_bits(1),
            f64::from_bits(1 << 63 | 1),
            f64::MAX,
            f64::MIN,
        ]);
        check(&f64s);
        // Every encoding of the key width decodes to a key.
        assert_eq!(f32::from_ordered(0).to_ordered(), 0);
        assert_eq!(
            f32::from_ordered(u64::from(u32::MAX)).to_ordered(),
            u64::from(u32::MAX)
        );
        assert_eq!(i32::from_ordered(0), i32::MIN);
        assert_eq!(i64::from_ordered(u64::MAX), i64::MAX);
    }
}
