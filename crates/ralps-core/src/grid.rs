use crate::{Bounds, Region, SortConfig, SortKey};

/// Coordinate system of a boundary grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spacing {
    Linear,
    Geometric,
}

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
    candidates(bounds, region, config, Spacing::Linear)
}

/// Geometric boundary candidates G_1, ..., G_{B-1} of one region.
///
/// The magnitude is `exp(ln(low) + (ln(high) - ln(low)) * i / B)`, computed in `f64`. Integer keys
/// round this value to an integer, which can differ from the exact nearest integer for large
/// magnitudes. Every candidate is clamped to the region bounds.
///
/// Candidates are approximate, and the last bits of `ln` and `exp` can differ between platforms. The
/// order is ascending up to this rounding. The rules of [`linear_candidates`] about regions, clipping,
/// deduplication and size also apply.
pub fn geometric_candidates<K: SortKey>(
    bounds: &Bounds<K>,
    region: Region,
    config: &SortConfig,
) -> Vec<K> {
    candidates(bounds, region, config, Spacing::Geometric)
}

fn candidates<K: SortKey>(
    bounds: &Bounds<K>,
    region: Region,
    config: &SortConfig,
    spacing: Spacing,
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
                    K::interpolate(range.max(), range.min(), index, intervals, spacing)
                } else {
                    K::interpolate(range.min(), range.max(), index, intervals, spacing)
                }
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Interpolate between positive integers. The result is between `low` and `high`.
pub(crate) fn interpolate_integer(
    low: u64,
    high: u64,
    index: usize,
    intervals: usize,
    spacing: Spacing,
) -> u64 {
    match spacing {
        Spacing::Linear => {
            // The product fits because both factors are below 2^64.
            let offset = u128::from(high - low) * index as u128 / intervals as u128;
            // The offset is at most high - low because index <= intervals.
            low + offset as u64
        }
        Spacing::Geometric => {
            // Large integers are rounded by the conversion, so clamp to the exact bounds.
            let magnitude = geometric(low as f64, high as f64, index, intervals);
            (magnitude.round() as u64).clamp(low, high)
        }
    }
}

/// Interpolate between positive finite values.
pub(crate) fn interpolate_float(
    low: f64,
    high: f64,
    index: usize,
    intervals: usize,
    spacing: Spacing,
) -> f64 {
    match spacing {
        // Dividing first keeps the product below `high`.
        Spacing::Linear => low + (high - low) * (index as f64 / intervals as f64),
        // The exponential can round past the largest finite value.
        Spacing::Geometric => geometric(low, high, index, intervals).clamp(low, high),
    }
}

fn geometric(low: f64, high: f64, index: usize, intervals: usize) -> f64 {
    let (low, high) = (low.ln(), high.ln());
    (low + (high - low) * (index as f64 / intervals as f64)).exp()
}
