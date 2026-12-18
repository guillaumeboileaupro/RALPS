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

/// Output positions reserved for each worker in each bin (R06, Lemma 3).
///
/// The input of a block is split into one chunk per worker, and each worker counts its own chunk.
/// Worker `t` then owns the positions `start(t, j)..start(t, j) + h(t, j)` of bin `j`, where
/// `start(t, j)` is the offset of the bin plus the counts of bin `j` in the chunks before `t`.
/// In the order bin, then worker, the ranges are adjacent and cover `0..key_count` exactly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerOffsets {
    bins: BinOffsets,
    worker_count: usize,
    /// One range per worker and bin, worker after worker.
    ranges: Vec<Range<usize>>,
}

impl WorkerOffsets {
    /// Reserve the ranges from one row of `bin_count` counts per worker, in chunk order.
    ///
    /// `chunk_lengths` gives the number of keys of each chunk. Before any range is computed, the
    /// counts must match the chunks: the same number of rows as chunks, `bin_count` counts in each
    /// row and a row sum equal to the chunk length. Otherwise the result is
    /// [`ContractViolation::CountMismatch`]. A sum or position that does not fit `usize` returns
    /// [`ContractViolation::ArithmeticOverflow`].
    pub fn new<R: AsRef<[u64]>>(
        bin_count: usize,
        counts: &[R],
        chunk_lengths: &[usize],
    ) -> Result<Self, ContractViolation> {
        if counts.len() != chunk_lengths.len() {
            return Err(ContractViolation::CountMismatch);
        }
        let mut bin_counts = vec![0_u64; bin_count];
        for (row, &length) in counts.iter().zip(chunk_lengths) {
            let row = row.as_ref();
            if row.len() != bin_count {
                return Err(ContractViolation::CountMismatch);
            }
            // The offsets of one chunk check its row sum, its overflow and its conversion.
            BinOffsets::new(row, length)?;
            for (total, &count) in bin_counts.iter_mut().zip(row) {
                *total = total
                    .checked_add(count)
                    .ok_or(ContractViolation::ArithmeticOverflow)?;
            }
        }
        let key_count = chunk_lengths
            .iter()
            .try_fold(0_usize, |total, &length| total.checked_add(length))
            .ok_or(ContractViolation::ArithmeticOverflow)?;
        let bins = BinOffsets::new(&bin_counts, key_count)?;
        let mut cursors = bins.positions[..bin_count].to_vec();
        let mut ranges = Vec::with_capacity(bin_count.saturating_mul(counts.len()));
        for row in counts {
            for (cursor, &count) in cursors.iter_mut().zip(row.as_ref()) {
                // The row sums are checked, so every count fits `usize` and every end is at most
                // the end of its bin.
                let start = *cursor;
                *cursor += count as usize;
                ranges.push(start..*cursor);
            }
        }
        let worker_count = counts.len();
        Ok(Self {
            bins,
            worker_count,
            ranges,
        })
    }

    /// Offsets of the bins, computed from the counts of all workers.
    pub fn bins(&self) -> &BinOffsets {
        &self.bins
    }

    /// Number of workers, which is also the number of chunks.
    pub fn worker_count(&self) -> usize {
        self.worker_count
    }

    pub fn bin_count(&self) -> usize {
        self.bins.positions.len() - 1
    }

    /// Ranges of one worker in ascending bin order.
    ///
    /// # Panics
    ///
    /// When `worker` is not below [`Self::worker_count`].
    pub(crate) fn worker_ranges(&self, worker: usize) -> &[Range<usize>] {
        let bins = self.bin_count();
        &self.ranges[worker * bins..(worker + 1) * bins]
    }

    /// Positions reserved for one worker in one bin, or `None` when there is no such pair.
    pub fn range(&self, worker: usize, bin: usize) -> Option<Range<usize>> {
        if worker >= self.worker_count || bin >= self.bin_count() {
            return None;
        }
        self.ranges.get(worker * self.bin_count() + bin).cloned()
    }
}
