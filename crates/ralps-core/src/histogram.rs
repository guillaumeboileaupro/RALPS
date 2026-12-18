use std::ops::Range;

use crate::{Bounds, ContractViolation, Region, RegionGrid, SortConfig, SortKey};

/// Grids of every region of a block, with one numbering of all cells in ascending key order.
///
/// Every key of a cell is before every key of the next cells, also when the cells are in different
/// regions. An empty region has no cell.
#[derive(Debug, Clone)]
pub struct BlockGrid<K> {
    regions: [Option<RegionGrid<K>>; Region::ALL.len()],
    /// First cell of each region, then the number of cells.
    offsets: [usize; Region::ALL.len() + 1],
}

impl<K: SortKey> BlockGrid<K> {
    /// Build the linear grid of each region that has keys.
    pub fn linear(bounds: &Bounds<K>, config: &SortConfig) -> Self {
        Self::build(|region| RegionGrid::linear(bounds, region, config))
    }

    /// Build the geometric grid of each region that has keys.
    pub fn geometric(bounds: &Bounds<K>, config: &SortConfig) -> Self {
        Self::build(|region| RegionGrid::geometric(bounds, region, config))
    }

    /// Build the union of the linear and geometric grids of each region that has keys.
    pub fn union(bounds: &Bounds<K>, config: &SortConfig) -> Self {
        Self::build(|region| RegionGrid::union(bounds, region, config))
    }

    /// Build the grid of each region that has keys from any candidate boundaries, such as quantile or
    /// radix candidates. Each candidate goes to its own region, where it is clipped, sorted and
    /// deduplicated like the other grids. The cells must then be counted exactly before a scatter.
    pub fn from_candidates(bounds: &Bounds<K>, candidates: &[K]) -> Self {
        Self::build(|region| {
            let own = candidates
                .iter()
                .copied()
                .filter(|key| key.region() == region);
            RegionGrid::from_candidates(bounds, region, own.collect())
        })
    }

    fn build(grid: impl Fn(Region) -> Option<RegionGrid<K>>) -> Self {
        let regions = Region::ALL.map(grid);
        let mut offsets = [0; Region::ALL.len() + 1];
        for (index, grid) in regions.iter().enumerate() {
            offsets[index + 1] = offsets[index] + grid.as_ref().map_or(0, RegionGrid::cell_count);
        }
        Self { regions, offsets }
    }

    /// Grid of one region, or `None` when the block has no key in it.
    pub fn region(&self, region: Region) -> Option<&RegionGrid<K>> {
        self.regions[region as usize].as_ref()
    }

    /// Cells of one region. The range is empty when the block has no key in it.
    pub fn region_cells(&self, region: Region) -> Range<usize> {
        self.offsets[region as usize]..self.offsets[region as usize + 1]
    }

    pub fn cell_count(&self) -> usize {
        self.offsets[Region::ALL.len()]
    }

    /// Return the only cell that contains the key (R04).
    pub fn cell_of(&self, key: K) -> Result<usize, ContractViolation> {
        let region = key.region();
        let grid = self
            .region(region)
            .ok_or(ContractViolation::KeyOutsideBounds)?;
        Ok(self.offsets[region as usize] + grid.cell_of(key)?)
    }

    /// Return the cell of `coarse` that contains each cell of this grid.
    pub(crate) fn parent_cells(&self, coarse: &Self) -> Result<Vec<usize>, ContractViolation> {
        let mut parents = Vec::with_capacity(self.cell_count());
        for region in Region::ALL {
            match (self.region(region), coarse.region(region)) {
                (None, None) => {}
                (Some(fine), Some(grid)) => {
                    let first = coarse.offsets[region as usize];
                    let cells = fine.parent_cells(grid)?;
                    parents.extend(cells.into_iter().map(|cell| first + cell));
                }
                _ => return Err(ContractViolation::InvalidBoundaries),
            }
        }
        Ok(parents)
    }
}

/// Exact number of keys in each cell of a [`BlockGrid`] (Lemma 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Histogram {
    counts: Vec<u64>,
}

impl Histogram {
    /// Read each key once and increment one counter. Each key needs one binary search.
    ///
    /// The grid must come from bounds that include `keys`. Otherwise the result is
    /// [`ContractViolation::KeyOutsideBounds`] and there is no partial histogram.
    pub fn count<K: SortKey>(grid: &BlockGrid<K>, keys: &[K]) -> Result<Self, ContractViolation> {
        let mut counts = vec![0; grid.cell_count()];
        for &key in keys {
            // A counter cannot overflow, because it is at most the length of the slice.
            counts[grid.cell_of(key)?] += 1;
        }
        Ok(Self { counts })
    }

    /// Add the counts of another chunk of the same block.
    ///
    /// Both histograms must use the same grid. Only a different number of cells is detected, as
    /// [`ContractViolation::CountMismatch`].
    pub fn merge(mut self, other: &Self) -> Result<Self, ContractViolation> {
        if self.counts.len() != other.counts.len() {
            return Err(ContractViolation::CountMismatch);
        }
        for (count, added) in self.counts.iter_mut().zip(&other.counts) {
            *count = count
                .checked_add(*added)
                .ok_or(ContractViolation::ArithmeticOverflow)?;
        }
        Ok(self)
    }

    /// Return the histogram of `coarse` without reading the keys again (Lemma 2).
    ///
    /// This histogram must be counted on `fine`, and every boundary of `coarse` must be a boundary of
    /// `fine`. For the union grid, `coarse` can be the linear or the geometric grid of the same bounds
    /// and configuration. The result is then the marginal histogram of this grid.
    pub fn marginal<K: SortKey>(
        &self,
        fine: &BlockGrid<K>,
        coarse: &BlockGrid<K>,
    ) -> Result<Self, ContractViolation> {
        if self.counts.len() != fine.cell_count() {
            return Err(ContractViolation::CountMismatch);
        }
        let mut counts = vec![0_u64; coarse.cell_count()];
        for (parent, &count) in fine.parent_cells(coarse)?.into_iter().zip(&self.counts) {
            counts[parent] = counts[parent]
                .checked_add(count)
                .ok_or(ContractViolation::ArithmeticOverflow)?;
        }
        Ok(Self { counts })
    }

    /// Counts in ascending cell order.
    pub fn counts(&self) -> &[u64] {
        &self.counts
    }

    /// Number of counted keys.
    pub fn total(&self) -> Result<u64, ContractViolation> {
        self.counts
            .iter()
            .try_fold(0_u64, |total, &count| total.checked_add(count))
            .ok_or(ContractViolation::ArithmeticOverflow)
    }
}

impl AsRef<[u64]> for Histogram {
    fn as_ref(&self) -> &[u64] {
        &self.counts
    }
}

#[cfg(test)]
mod tests {
    use super::{BlockGrid, Histogram};
    use crate::ContractViolation::{ArithmeticOverflow, CountMismatch};
    use crate::{Bounds, SortParameters};

    fn histogram(counts: &[u64]) -> Histogram {
        Histogram {
            counts: counts.to_vec(),
        }
    }

    #[test]
    fn overflow_and_different_grids_are_reported() {
        let full = histogram(&[1, u64::MAX]);
        assert_eq!(full.total(), Err(ArithmeticOverflow));
        assert_eq!(
            full.clone().merge(&histogram(&[0, 1])),
            Err(ArithmeticOverflow)
        );
        assert_eq!(
            full.clone().merge(&histogram(&[1, 0])),
            Ok(histogram(&[2, u64::MAX]))
        );
        assert_eq!(full.merge(&histogram(&[1])), Err(CountMismatch));
    }

    #[test]
    fn marginal_overflow_is_reported() {
        let parameters = SortParameters {
            grid_intervals: 2,
            ..SortParameters::default()
        };
        let (bounds, config) = (Bounds::of(&[1_u32, 100]), parameters.validate().unwrap());
        // The boundaries are 10 and 51. The linear grid only has 51.
        let union = BlockGrid::union(&bounds, &config);
        let linear = BlockGrid::linear(&bounds, &config);
        let result = histogram(&[u64::MAX, 1, 0]).marginal(&union, &linear);
        assert_eq!(result, Err(ArithmeticOverflow));
    }
}
