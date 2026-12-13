use std::ops::Range;

use crate::{Bounds, ContractViolation, Region, RegionGrid, SortConfig, SortKey};

/// Union grids of every region of a block, with one numbering of all cells in ascending key order.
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
    /// Build the union of the linear and geometric grids in each region that has keys.
    pub fn union(bounds: &Bounds<K>, config: &SortConfig) -> Self {
        let regions = Region::ALL.map(|region| RegionGrid::union(bounds, region, config));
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
}

/// Exact number of keys in each cell of a [`BlockGrid`] (Lemma 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnionHistogram {
    counts: Vec<u64>,
}

impl UnionHistogram {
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

#[cfg(test)]
mod tests {
    use super::UnionHistogram;
    use crate::ContractViolation::{ArithmeticOverflow, CountMismatch};

    fn histogram(counts: &[u64]) -> UnionHistogram {
        UnionHistogram {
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
}
