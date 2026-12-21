use crate::{ContractViolation, WorkerOffsets};

/// Copy each key of each chunk into the range reserved for its worker and bin (R06, Lemma 3).
///
/// `chunks` are the chunks counted for `offsets`, in the same order, and `bin_of` is the bin function
/// of the count pass. The chunks are processed one after the other on the calling thread. Each worker
/// writes its keys in chunk order through one cursor per bin, so the output is the stable order of
/// the keys by bin. The first `key_count` positions of `output` are written and the rest is left
/// unchanged.
///
/// Before any write, the number of chunks must equal the number of workers and each chunk must have
/// as many keys as its ranges hold. Otherwise the result is [`ContractViolation::CountMismatch`].
/// An output shorter than the keys returns [`ContractViolation::OutputTooSmall`]. In both cases
/// `output` is unchanged.
///
/// A key whose bin has no position left in the range of its worker returns
/// [`ContractViolation::RangeExhausted`]. This happens when the bin function does not give the bins
/// of the count pass, or gives a bin that does not exist. An error of `bin_of` is returned as is. After
/// such an error, `output` is incomplete and must not be used. The chunks are never modified.
pub fn scatter<K: Copy>(
    chunks: &[&[K]],
    offsets: &WorkerOffsets,
    bin_of: impl Fn(K) -> Result<usize, ContractViolation>,
    output: &mut [K],
) -> Result<(), ContractViolation> {
    check_scatter(chunks, offsets, output)?;
    for (worker, chunk) in chunks.iter().enumerate() {
        let mut cursors = offsets.worker_ranges(worker).to_vec();
        for &key in chunk.iter() {
            let bin = bin_of(key)?;
            let position = cursors
                .get_mut(bin)
                .and_then(Iterator::next)
                .ok_or(ContractViolation::RangeExhausted { worker, bin })?;
            output[position] = key;
        }
        // Each chunk has as many keys as its ranges hold, and no cursor passed the end of its range.
        // Every cursor is therefore at the end of its range.
    }
    Ok(())
}

/// The checks of [`scatter`] before any write, for a backend that has its own scatter.
///
/// The result is [`ContractViolation::CountMismatch`] when the chunks do not have the lengths counted for
/// `offsets`, and then [`ContractViolation::OutputTooSmall`] when the output is shorter than the keys.
pub fn check_scatter<K>(
    chunks: &[&[K]],
    offsets: &WorkerOffsets,
    output: &[K],
) -> Result<(), ContractViolation> {
    if chunks.len() != offsets.worker_count() {
        return Err(ContractViolation::CountMismatch);
    }
    for (worker, chunk) in chunks.iter().enumerate() {
        // The ranges are inside `0..key_count`, so their sum cannot overflow.
        let reserved: usize = offsets
            .worker_ranges(worker)
            .iter()
            .map(|range| range.len())
            .sum();
        if chunk.len() != reserved {
            return Err(ContractViolation::CountMismatch);
        }
    }
    let key_count = offsets.bins().positions().last().copied().unwrap_or(0);
    if output.len() < key_count {
        return Err(ContractViolation::OutputTooSmall);
    }
    Ok(())
}
