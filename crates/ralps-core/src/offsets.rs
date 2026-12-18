use std::ops::Range;

use crate::ContractViolation;

/// Output positions reserved for each bin: the exclusive prefix sums of the bin counts (R06).
///
/// Bin `j` starts at the sum of the counts before it. The ranges of consecutive bins are adjacent
/// and cover `0..key_count` exactly. An empty bin has an empty range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinOffsets {
    /// First position of each bin, then the number of keys.
    positions: Vec<usize>,
}

impl BinOffsets {
    /// Compute the offsets of `counts`, given in ascending bin order, for a block of `key_count` keys.
    ///
    /// A position that does not fit `usize` returns [`ContractViolation::ArithmeticOverflow`]. Counts
    /// that do not sum to `key_count` return [`ContractViolation::CountMismatch`].
    pub fn new(counts: &[u64], key_count: usize) -> Result<Self, ContractViolation> {
        let mut positions = Vec::with_capacity(counts.len() + 1);
        let mut position = 0_usize;
        positions.push(position);
        for &count in counts {
            position = usize::try_from(count)
                .ok()
                .and_then(|count| position.checked_add(count))
                .ok_or(ContractViolation::ArithmeticOverflow)?;
            positions.push(position);
        }
        if position != key_count {
            return Err(ContractViolation::CountMismatch);
        }
        Ok(Self { positions })
    }

    /// First position of each bin, then the number of keys.
    pub fn positions(&self) -> &[usize] {
        &self.positions
    }

    /// Positions reserved for one bin, or `None` when there is no such bin.
    pub fn range(&self, bin: usize) -> Option<Range<usize>> {
        match self.positions.get(bin..)? {
            [start, end, ..] => Some(*start..*end),
            _ => None,
        }
    }
}
