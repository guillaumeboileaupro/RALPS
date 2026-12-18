use crate::{Bounds, SortKey};

/// Largest digit width of [`radix_candidates`]. It allows up to 65,535 boundaries.
pub const MAX_DIGIT_BITS: u32 = 16;

/// Keys at evenly spaced positions: position `i * len / size` for `i` in `0..size`. With `size` at
/// least the number of keys, every key is returned. The sample depends only on its arguments.
pub fn sample_keys<K: Copy>(keys: &[K], size: usize) -> Vec<K> {
    if size >= keys.len() {
        return keys.to_vec();
    }
    (0..size)
        .map(|index| keys[(index as u128 * keys.len() as u128 / size as u128) as usize])
        .collect()
}

/// Boundaries at the quantiles of a sample: the keys of rank `i * len / bins` in the sorted sample,
/// for `i` in `1..bins` (METHOD.md, Section 5).
///
/// They are only boundaries. The bins they make must be counted exactly over all keys before a
/// scatter, because a sample cannot give the counts. Repeated boundaries are removed by the grid.
pub fn quantile_candidates<K: SortKey>(sample: &[K], bins: usize) -> Vec<K> {
    let mut sorted = sample.to_vec();
    sorted.sort_unstable_by(K::total_order);
    (1..bins)
        .map(|index| index as u128 * sorted.len() as u128 / bins as u128)
        .filter_map(|rank| sorted.get(rank as usize).copied())
        .collect()
}

/// Boundaries at the leading digit of an encoding that follows the total order.
///
/// The digit has `digit_bits` bits, clamped to `1..=MAX_DIGIT_BITS`, and starts at the highest bit in
/// which the smallest and largest keys differ. Each boundary is the smallest key with its digit value,
/// so the cells are the digit values between the bounds, as in a radix pass. For positive normal
/// floats, the cells are those of Lemma 11. A block with fewer than two distinct keys has no boundary.
pub fn radix_candidates<K: SortKey>(bounds: &Bounds<K>, digit_bits: u32) -> Vec<K> {
    let Some(range) = bounds.overall() else {
        return Vec::new();
    };
    let (low, high) = (range.min().to_ordered(), range.max().to_ordered());
    let differing = u64::BITS - (low ^ high).leading_zeros();
    if differing == 0 {
        return Vec::new();
    }
    let digit_bits = digit_bits.clamp(1, MAX_DIGIT_BITS).min(differing);
    let shift = differing - digit_bits;
    ((low >> shift) + 1..=high >> shift)
        .map(|digit| K::from_ordered(digit << shift))
        .collect()
}
