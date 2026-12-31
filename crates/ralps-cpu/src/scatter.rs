use std::mem;

use ralps_core::{check_scatter, ContractViolation, WorkerOffsets};
use rayon::prelude::*;

use crate::CpuPool;

/// Copy each key of each chunk into the positions reserved for its chunk and bin, on the workers of
/// `pool` (R06, R10, Lemma 3).
///
/// The output and the result are those of [`ralps_core::scatter`] for every number of workers. The checks
/// before the first write are also the same. If several chunks have an error, the error of the first one
/// is returned after every chunk has finished. The output is then incomplete and must not be used.
///
/// The output is first cut into one slice per chunk and bin. A task owns the slices of its chunk, and no
/// other task can write there. The compiler proves this, because the slices are exclusive borrows and the
/// crate has no unsafe code. The slices take the place of the cursors of the sequential scatter, so they
/// use one slice per chunk and bin instead of one position range per bin. [`crate::block_plan`] counts
/// them.
pub fn scatter_chunks<K: Copy + Send + Sync>(
    pool: &CpuPool,
    chunks: &[&[K]],
    offsets: &WorkerOffsets,
    bin_of: impl Fn(K) -> Result<usize, ContractViolation> + Sync,
    output: &mut [K],
) -> Result<(), ContractViolation> {
    check_scatter(chunks, offsets, output)?;
    let bins = offsets.bin_count();
    if bins == 0 {
        // The checked chunks have no key.
        return Ok(());
    }
    let mut slices = cut_output(offsets, output)?;
    let results: Vec<Result<(), ContractViolation>> = pool.run(|| {
        slices
            .par_chunks_mut(bins)
            .with_max_len(1)
            .zip(chunks)
            .enumerate()
            .map(|(worker, (slices, chunk))| place(worker, chunk, &bin_of, slices))
            .collect()
    });
    results.into_iter().collect()
}

/// Cut the output into the ranges of `offsets`. The result has one slice per chunk and bin, chunk after
/// chunk.
pub(crate) fn cut_output<'a, K>(
    offsets: &WorkerOffsets,
    output: &'a mut [K],
) -> Result<Vec<&'a mut [K]>, ContractViolation> {
    let (bins, workers) = (offsets.bin_count(), offsets.worker_count());
    let mut slices: Vec<&mut [K]> = Vec::new();
    slices.resize_with(bins * workers, Default::default);
    let mut rest = output;
    // The ranges are adjacent in the order bin, then chunk.
    for bin in 0..bins {
        for worker in 0..workers {
            let range = offsets.range(worker, bin);
            let (slice, others) = range
                .and_then(|range| mem::take(&mut rest).split_at_mut_checked(range.len()))
                .ok_or(ContractViolation::OutputTooSmall)?;
            slices[worker * bins + bin] = slice;
            rest = others;
        }
    }
    Ok(slices)
}

/// Copy the keys of one chunk to the front of its slices, in chunk order. Each slice keeps only the
/// positions that are not written yet.
fn place<K: Copy>(
    worker: usize,
    chunk: &[K],
    bin_of: impl Fn(K) -> Result<usize, ContractViolation>,
    slices: &mut [&mut [K]],
) -> Result<(), ContractViolation> {
    for &key in chunk {
        let bin = bin_of(key)?;
        let exhausted = ContractViolation::RangeExhausted { worker, bin };
        let slice = slices.get_mut(bin).ok_or(exhausted)?;
        let (position, rest) = mem::take(slice).split_first_mut().ok_or(exhausted)?;
        *position = key;
        *slice = rest;
    }
    Ok(())
}
