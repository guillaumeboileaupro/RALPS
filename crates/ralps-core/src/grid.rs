use crate::{Bounds, ContractViolation, KeyRange, Region, SortConfig, SortKey};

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

/// Ordered partition of one region into cells (R05 and the contract of METHOD.md, Section 4).
///
/// The boundaries are the region minimum, the interior boundaries and the region maximum. They are
/// strictly increasing in the total order. Each cell contains its lower boundary. Only the last cell
/// contains its upper boundary. A constant region has one cell and no interior boundary.
#[derive(Debug, Clone)]
pub struct RegionGrid<K> {
    range: KeyRange<K>,
    interior: Vec<K>,
    index: Option<CellIndex>,
}

/// Largest number of index entries for each cell of a region. The index of a region therefore takes at
/// most `INDEX_ENTRIES_PER_CELL` `u32` values for each cell.
pub const INDEX_ENTRIES_PER_CELL: usize = 8;

/// Largest number of boundaries in one bucket for which a search compares a fixed number of boundaries
/// without branches. A larger bucket is searched by bisection.
const MAX_SCAN_WIDTH: usize = 8;

/// Largest precision of an index: 64 buckets for each power of two of the distance to the region minimum.
const MAX_INDEX_PRECISION: u32 = 7;

/// Index of the interior boundaries by bucket, so that a search reads only the boundaries of one bucket.
///
/// The bucket of a key depends on its distance `d` to the region minimum, in the encoding whose order
/// is the total order: on `d` itself while `d < 2^p`, and above on the power of two of `d` and the
/// `p - 1` bits that follow its leading one. Larger keys have larger or equal buckets, so the
/// boundaries of one bucket are consecutive. Every power of two holds `2^(p - 1)` buckets of equal
/// width, which separates the boundaries of linear and geometric grids alike.
#[derive(Debug, Clone)]
struct CellIndex {
    min: u64,
    precision: u32,
    /// Number of interior boundaries in all the earlier buckets, for every bucket and one more.
    first: Vec<u32>,
    /// Largest number of boundaries in one bucket.
    width: usize,
}

impl CellIndex {
    /// The most precise index within `INDEX_ENTRIES_PER_CELL` entries per cell, or `None` when even
    /// the least precise one is larger, which happens for grids of a few cells.
    fn new<K: SortKey>(range: KeyRange<K>, interior: &[K]) -> Option<Self> {
        let min = range.min().to_ordered();
        let span = range.max().to_ordered() - min;
        let limit = (interior.len() + 1).checked_mul(INDEX_ENTRIES_PER_CELL)?;
        u32::try_from(interior.len()).ok()?;
        let precision = (1..=MAX_INDEX_PRECISION)
            .rev()
            .find(|&precision| bucket(span, precision) + 2 <= limit)?;
        let mut first = vec![0_u32; bucket(span, precision) + 2];
        for boundary in interior {
            first[bucket(boundary.to_ordered() - min, precision) + 1] += 1;
        }
        for index in 1..first.len() {
            first[index] += first[index - 1];
        }
        let width = first.windows(2).map(|pair| pair[1] - pair[0]).max();
        Some(Self {
            min,
            precision,
            width: width.unwrap_or(0) as usize,
            first,
        })
    }

    /// Cell of a key between the region bounds.
    fn cell_of<K: SortKey>(&self, interior: &[K], key: K) -> usize {
        let bucket = bucket(key.to_ordered() - self.min, self.precision);
        let start = self.first[bucket] as usize;
        let is_below = |boundary: &K| boundary.total_order(&key).is_le();
        // Every boundary of an earlier bucket is below the key, and every boundary of a later bucket
        // is above it. The next `width` boundaries therefore hold every boundary of the bucket, and the
        // others are not counted. A sum has no branch that depends on the key, unlike a bisection.
        if self.width <= MAX_SCAN_WIDTH {
            let next = interior.iter().skip(start).take(self.width);
            start + next.filter(|boundary| is_below(boundary)).count()
        } else {
            let end = self.first[bucket + 1] as usize;
            start + interior[start..end].partition_point(is_below)
        }
    }
}

/// Bucket of a distance `d` to the region minimum for an index with `precision` bits, from 1 to 63. It
/// never decreases when `d` grows, and it is below `(66 - precision) * 2^(precision - 1)`.
fn bucket(distance: u64, precision: u32) -> usize {
    let width = u64::BITS - distance.leading_zeros();
    if width <= precision {
        distance as usize
    } else {
        // The leading bits are in 2^(p - 1)..2^p, so consecutive powers of two get consecutive buckets.
        let shift = width - precision;
        ((shift as usize) << (precision - 1)) + (distance >> shift) as usize
    }
}

impl<K: SortKey> RegionGrid<K> {
    /// Clip, sort and deduplicate any candidates. Return `None` when the region has no key.
    ///
    /// Candidates need no order. NaNs and keys of other regions are discarded with every candidate
    /// that is not strictly between the region bounds.
    pub fn from_candidates(bounds: &Bounds<K>, region: Region, candidates: Vec<K>) -> Option<Self> {
        let range = bounds.region(region)?;
        let mut interior = candidates;
        interior.retain(|key| {
            range.min().total_order(key).is_lt() && key.total_order(&range.max()).is_lt()
        });
        interior.sort_unstable_by(K::total_order);
        // Float equality would merge keys that differ in the total order.
        interior.dedup_by(|left, right| left.total_order(right).is_eq());
        let index = CellIndex::new(range, &interior);
        Some(Self {
            range,
            interior,
            index,
        })
    }

    /// Linear grid alone. It has at most B cells.
    pub fn linear(bounds: &Bounds<K>, region: Region, config: &SortConfig) -> Option<Self> {
        Self::from_candidates(bounds, region, linear_candidates(bounds, region, config))
    }

    /// Geometric grid alone. It has at most B cells.
    pub fn geometric(bounds: &Bounds<K>, region: Region, config: &SortConfig) -> Option<Self> {
        Self::from_candidates(bounds, region, geometric_candidates(bounds, region, config))
    }

    /// Union of the linear and geometric grids. It has at most 2B - 1 cells (Lemma 1).
    pub fn union(bounds: &Bounds<K>, region: Region, config: &SortConfig) -> Option<Self> {
        let mut candidates = linear_candidates(bounds, region, config);
        candidates.extend(geometric_candidates(bounds, region, config));
        Self::from_candidates(bounds, region, candidates)
    }

    /// Smallest and largest key of the region.
    pub fn range(&self) -> KeyRange<K> {
        self.range
    }

    /// Strictly increasing boundaries between the region bounds, which are excluded.
    pub fn interior(&self) -> &[K] {
        &self.interior
    }

    pub fn cell_count(&self) -> usize {
        self.interior.len() + 1
    }

    /// Bytes of the index that [`RegionGrid::cell_of`] uses. They are at most
    /// [`INDEX_ENTRIES_PER_CELL`] `u32` values for each cell, and 0 for a grid without an index.
    pub fn index_bytes(&self) -> usize {
        self.index
            .as_ref()
            .map_or(0, |index| std::mem::size_of_val(&index.first[..]))
    }

    /// Return the cell of `coarse` that contains each cell of this grid.
    ///
    /// Every boundary of `coarse` must be a boundary of this grid, with the same region bounds.
    /// Otherwise a cell could be split between two cells, and the result is
    /// [`ContractViolation::InvalidBoundaries`].
    pub fn parent_cells(&self, coarse: &Self) -> Result<Vec<usize>, ContractViolation> {
        let is_same = |left: &K, right: &K| left.total_order(right).is_eq();
        let (range, other) = (self.range, coarse.range);
        if !is_same(&range.min(), &other.min()) || !is_same(&range.max(), &other.max()) {
            return Err(ContractViolation::InvalidBoundaries);
        }
        let mut parents = Vec::with_capacity(self.cell_count());
        let mut parent = 0;
        parents.push(parent);
        for boundary in &self.interior {
            // Both lists are increasing, so one pass finds every common boundary.
            let next = coarse.interior.get(parent);
            if next.is_some_and(|next| is_same(next, boundary)) {
                parent += 1;
            }
            parents.push(parent);
        }
        if parent == coarse.interior.len() {
            Ok(parents)
        } else {
            Err(ContractViolation::InvalidBoundaries)
        }
    }

    /// Return the only cell that contains the key (Lemma 1). A boundary belongs to the cell above it.
    ///
    /// A key outside the region bounds is an error. It is never moved into a cell. When the grid has an
    /// index, the search reads only the boundaries of the bucket of the key, with the same result.
    pub fn cell_of(&self, key: K) -> Result<usize, ContractViolation> {
        let is_below = key.total_order(&self.range.min()).is_lt();
        if is_below || key.total_order(&self.range.max()).is_gt() {
            return Err(ContractViolation::KeyOutsideBounds);
        }
        // Float comparison would not order NaNs or separate the two zeros.
        Ok(match &self.index {
            Some(index) => index.cell_of(&self.interior, key),
            None => self
                .interior
                .partition_point(|boundary| boundary.total_order(&key).is_le()),
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buckets_follow_the_distance_without_gaps() {
        for precision in 1..=MAX_INDEX_PRECISION {
            let mut previous = 0;
            let mut distances: Vec<u64> = (0..300).collect();
            for width in 2..64 {
                let power = 1_u64 << width;
                distances.extend([power - 1, power, power + 1, power + power / 3]);
            }
            distances.push(u64::MAX);
            distances.sort_unstable();
            for distance in distances {
                let current = bucket(distance, precision);
                // A bucket follows the previous one or is the same.
                assert!(current == previous || current == previous + 1 || distance > 300);
                assert!(current >= previous, "{precision} {distance}");
                previous = current;
            }
            let largest = (66 - precision as usize) << (precision - 1);
            assert_eq!(bucket(u64::MAX, precision), largest - 1);
        }
        // Precision 3: 0..8 directly, then 4 buckets for each power of two.
        let buckets: Vec<usize> = [7, 8, 9, 10, 15, 16, 19, 20].map(|d| bucket(d, 3)).to_vec();
        assert_eq!(buckets, [7, 8, 8, 9, 11, 12, 12, 13]);
    }
}
