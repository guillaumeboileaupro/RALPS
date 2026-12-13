use crate::{Bounds, Region, SortConfig, SortKey};

/// Linear boundary candidates L_1, ..., L_{B-1} of one region, in ascending key order.
///
/// The grid is built on magnitudes, so a negative region mirrors the positive one. Integer candidates
/// are exact: the magnitude is `low + floor((high - low) * i / B)`. Float candidates are rounded.
///
/// Candidates can be repeated or equal to a region bound. They must be clipped and deduplicated before
/// use (METHOD.md, Section 4). Absent or constant regions, zeros, infinities and NaNs have none.
///
/// The result holds up to B - 1 keys. Call this only for nodes with more than B keys, as the
/// configuration guarantees for nodes above `small_node_keys`.
pub fn linear_candidates<K: SortKey>(
    bounds: &Bounds<K>,
    region: Region,
    config: &SortConfig,
) -> Vec<K> {
    let intervals = config.grid_intervals();
    let is_negative = match region {
        Region::Negative => true,
        Region::Positive => false,
        _ => return Vec::new(),
    };
    match bounds.region(region) {
        Some(range) if !range.is_constant() => (1..intervals)
            .map(|index| {
                if is_negative {
                    // Larger magnitudes are smaller keys, so visit them first.
                    let index = intervals - index;
                    K::linear_magnitude(range.max(), range.min(), index, intervals)
                } else {
                    K::linear_magnitude(range.min(), range.max(), index, intervals)
                }
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Return `low + floor((high - low) * index / intervals)`. The product fits because both factors are
/// below 2^64.
pub(crate) fn interpolate_integer(low: u64, high: u64, index: usize, intervals: usize) -> u64 {
    let offset = u128::from(high - low) * index as u128 / intervals as u128;
    // The offset is at most high - low because index <= intervals.
    low + offset as u64
}

/// Interpolate between positive finite values. Dividing first keeps the product below `high`.
pub(crate) fn interpolate_float(low: f64, high: f64, index: usize, intervals: usize) -> f64 {
    low + (high - low) * (index as f64 / intervals as f64)
}
