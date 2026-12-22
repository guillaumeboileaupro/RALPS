use std::ops::Range;

use crate::{BlockGrid, ContractViolation, CostModel, SortKey, SplitEstimate, TargetLoad};

/// A candidate partition of a node: consecutive groups of union cells, in ascending key order
/// (METHOD.md, Section 5).
///
/// Each bin is one group. Its count is the sum of the counts of its cells, so no key is read again.
/// Because the groups are contiguous, the bins keep the order of the cells (Lemma 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partition {
    /// First cell of each bin, then the number of cells.
    starts: Vec<usize>,
    counts: Vec<u64>,
    /// Bin of each cell, so that the scatter finds a bin without a search.
    cell_bins: Vec<usize>,
}

impl Partition {
    /// Group the cells so that bin `j` starts at cell `first_cells[j]`.
    ///
    /// The first cells must be strictly increasing, start at 0 and be below the number of cells. A
    /// block without cells has no bin. Otherwise the result is [`ContractViolation::InvalidBoundaries`].
    /// A bin count that does not fit `u64` returns [`ContractViolation::ArithmeticOverflow`].
    pub fn from_first_cells(
        cell_counts: &[u64],
        first_cells: &[usize],
    ) -> Result<Self, ContractViolation> {
        let cells = cell_counts.len();
        let starts_at_zero = first_cells.first().map_or(cells == 0, |&first| first == 0);
        let increasing = first_cells.windows(2).all(|pair| pair[0] < pair[1]);
        let inside = first_cells.last().is_none_or(|&last| last < cells);
        if !starts_at_zero || !increasing || !inside {
            return Err(ContractViolation::InvalidBoundaries);
        }
        let mut starts = first_cells.to_vec();
        starts.push(cells);
        let cell_bins = bins_of_cells(&starts);
        let counts = starts
            .windows(2)
            .map(|pair| {
                cell_counts[pair[0]..pair[1]]
                    .iter()
                    .try_fold(0_u64, |sum, &count| sum.checked_add(count))
                    .ok_or(ContractViolation::ArithmeticOverflow)
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            starts,
            counts,
            cell_bins,
        })
    }

    /// One bin per cell: the whole union grid.
    pub fn cells(cell_counts: &[u64]) -> Self {
        let cells = cell_counts.len();
        Self {
            counts: cell_counts.to_vec(),
            starts: (0..=cells).collect(),
            cell_bins: (0..cells).collect(),
        }
    }

    /// One bin per cell of `coarse`, such as the linear or the geometric grid of the same bounds.
    ///
    /// Every boundary of `coarse` must be a boundary of `fine`, and `cell_counts` must be counted on
    /// `fine`. Otherwise the result is [`ContractViolation::InvalidBoundaries`] or
    /// [`ContractViolation::CountMismatch`].
    pub fn nested<K: SortKey>(
        cell_counts: &[u64],
        fine: &BlockGrid<K>,
        coarse: &BlockGrid<K>,
    ) -> Result<Self, ContractViolation> {
        if cell_counts.len() != fine.cell_count() {
            return Err(ContractViolation::CountMismatch);
        }
        let parents = fine.parent_cells(coarse)?;
        let first_cells: Vec<usize> = (0..parents.len())
            .filter(|&cell| cell == 0 || parents[cell] != parents[cell - 1])
            .collect();
        Self::from_first_cells(cell_counts, &first_cells)
    }

    /// Merge consecutive cells while a bin stays within the overload limit of `target`.
    ///
    /// A bin is closed before a nonempty cell that would take it above the limit. A cell above the
    /// limit is therefore a bin on its own, which the recursion can refine. Empty cells join the
    /// current bin. This gives the fewest bins in which every bin with two or more nonempty cells is
    /// within the limit. A bin count that does not fit `u64` returns
    /// [`ContractViolation::ArithmeticOverflow`].
    pub fn coalesce(cell_counts: &[u64], target: &TargetLoad) -> Result<Self, ContractViolation> {
        let limit = target.limit();
        let mut first_cells = Vec::new();
        let mut current: u128 = 0;
        for (cell, &count) in cell_counts.iter().enumerate() {
            let count = u128::from(count);
            if first_cells.is_empty() || (count > 0 && current > 0 && current + count > limit) {
                first_cells.push(cell);
                current = 0;
            }
            current += count;
        }
        Self::from_first_cells(cell_counts, &first_cells)
    }

    pub fn bin_count(&self) -> usize {
        self.counts.len()
    }

    /// Number of keys in each bin.
    pub fn counts(&self) -> &[u64] {
        &self.counts
    }

    /// Cells of one bin, or `None` when there is no such bin.
    pub fn cells_of(&self, bin: usize) -> Option<Range<usize>> {
        match self.starts.get(bin..)? {
            [start, end, ..] => Some(*start..*end),
            _ => None,
        }
    }

    /// Bin that contains a cell, read from a table of one bin per cell. A cell outside the grid returns
    /// [`ContractViolation::KeyOutsideBounds`].
    pub fn bin_of_cell(&self, cell: usize) -> Result<usize, ContractViolation> {
        self.cell_bins
            .get(cell)
            .copied()
            .ok_or(ContractViolation::KeyOutsideBounds)
    }

    /// Add the cell counts of one chunk into the bins of this partition.
    pub fn group(&self, cell_counts: &[u64]) -> Result<Vec<u64>, ContractViolation> {
        if Some(&cell_counts.len()) != self.starts.last() {
            return Err(ContractViolation::CountMismatch);
        }
        Ok(Self::from_first_cells(cell_counts, &self.starts[..self.bin_count()])?.counts)
    }
}

/// Bin of each cell for the first cells of the bins followed by the number of cells.
fn bins_of_cells(starts: &[usize]) -> Vec<usize> {
    let cells = starts.last().copied().unwrap_or(0);
    let mut bins = Vec::with_capacity(cells);
    for (bin, pair) in starts.windows(2).enumerate() {
        bins.resize(pair[1], bin);
    }
    bins
}

/// Index of the accepted candidate with the smallest predicted time, with its estimate, or `None`
/// when no candidate is accepted. The node is then a leaf. Ties keep the first candidate.
pub fn choose_partition(
    model: &CostModel,
    candidates: &[Partition],
) -> Option<(usize, SplitEstimate)> {
    let mut best: Option<(usize, SplitEstimate)> = None;
    for (index, candidate) in candidates.iter().enumerate() {
        let estimate = model.estimate(candidate.counts());
        let better = best.is_none_or(|(_, chosen)| estimate.predicted() < chosen.predicted());
        if estimate.accepts() && better {
            best = Some((index, estimate));
        }
    }
    best
}
