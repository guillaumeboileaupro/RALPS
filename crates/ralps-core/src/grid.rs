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
        Some(Self { range, interior })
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
    /// A key outside the region bounds is an error. It is never moved into a cell.
    pub fn cell_of(&self, key: K) -> Result<usize, ContractViolation> {
        let is_below = key.total_order(&self.range.min()).is_lt();
        if is_below || key.total_order(&self.range.max()).is_gt() {
            return Err(ContractViolation::KeyOutsideBounds);
        }
        // Float comparison would not order NaNs or separate the two zeros.
        Ok(self
            .interior
            .partition_point(|boundary| boundary.total_order(&key).is_le()))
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
