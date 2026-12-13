use std::cmp::Ordering;
use std::fmt::Debug;

mod sealed {
    pub trait Sealed {}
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
}

macro_rules! impl_sort_key {
    ($key:ty, $bits:ty, $order:path, $to_bits:expr) => {
        impl sealed::Sealed for $key {}

        impl SortKey for $key {
            type Bits = $bits;

            fn total_order(&self, other: &Self) -> Ordering {
                $order(self, other)
            }

            fn key_bits(self) -> $bits {
                $to_bits(self)
            }
        }
    };
}

impl_sort_key!(u32, u32, Ord::cmp, |key| key);
impl_sort_key!(u64, u64, Ord::cmp, |key| key);
impl_sort_key!(i32, u32, Ord::cmp, |key| key as u32);
impl_sort_key!(i64, u64, Ord::cmp, |key| key as u64);
impl_sort_key!(f32, u32, f32::total_cmp, f32::to_bits);
impl_sort_key!(f64, u64, f64::total_cmp, f64::to_bits);
