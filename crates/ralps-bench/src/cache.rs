//! Times of the memory passes of a split, to see where the cache and the memory bandwidth limit them (P08.5).

use std::hint::black_box;
use std::thread;
use std::time::Instant;

use ralps_core::{
    scatter, BlockGrid, BlockSettings, Bounds, ContractViolation, SortKey, WorkerOffsets,
};
use ralps_cpu::{count_chunks, reduce_counts, scatter_chunks, CpuPool};

use crate::ScalingError;

/// Times of the passes over the keys of one split, in nanoseconds, for one number of threads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemoryPasses {
    /// Read every key once and add its bits: 8 bytes read per key.
    pub read_ns: u64,
    /// Copy every key to another array: 8 bytes read and 8 bytes written per key.
    pub copy_ns: u64,
    /// The private histograms of the chunks on the union grid, with `count_chunks`.
    pub count_ns: u64,
    /// The scatter of the keys into one bin per cell, with `scatter_chunks`.
    pub scatter_ns: u64,
}

/// Time the passes of a split of `keys` on its union grid, with the threads of `pool`.
///
/// With several workers, the read and the copy cut the keys into one part per worker, each on its own thread, whose
/// start is timed. With one worker, they run on the calling thread. The count and the scatter
/// use the chunks of `settings` on the pool, as the parallel recursion does. Every output is written once before it is
/// timed, so no time includes the first use of its memory. The scatter is compared with the sequential scatter
/// outside the measured time, and a different output is an error.
pub fn time_memory_passes<K: SortKey>(
    pool: &CpuPool,
    keys: &[K],
    settings: &BlockSettings,
) -> Result<MemoryPasses, ScalingError> {
    passes(pool, keys, settings).map_err(ScalingError::Internal)
}

fn passes<K: SortKey>(
    pool: &CpuPool,
    keys: &[K],
    settings: &BlockSettings,
) -> Result<MemoryPasses, ContractViolation> {
    let workers = pool.workers().get();
    let part = keys.len().div_ceil(workers).max(1);

    let add = |part: &[K]| {
        part.iter()
            .fold(0_u64, |sum, key| sum.wrapping_add(key.to_ordered()))
    };
    let start = Instant::now();
    // One thread reads and copies on the calling thread, so its time has no thread start.
    let sums = if workers == 1 {
        add(keys)
    } else {
        thread::scope(|scope| {
            let tasks: Vec<_> = keys
                .chunks(part)
                .map(|part| scope.spawn(move || add(part)))
                .collect();
            let sums = tasks.into_iter().map(|task| task.join().unwrap_or(0));
            sums.fold(0_u64, u64::wrapping_add)
        })
    };
    let read_ns = elapsed(start);
    black_box(sums);

    // Another order, so that a copy that writes nothing is detected.
    let mut copied: Vec<K> = keys.iter().rev().copied().collect();
    let start = Instant::now();
    if workers == 1 {
        copied.copy_from_slice(keys);
    } else {
        thread::scope(|scope| {
            for (target, source) in copied.chunks_mut(part).zip(keys.chunks(part)) {
                scope.spawn(move || target.copy_from_slice(source));
            }
        });
    }
    let copy_ns = elapsed(start);
    black_box(&copied);

    let config = &settings.config;
    let grid = BlockGrid::union(&Bounds::of(keys), config);
    let start = Instant::now();
    let rows = count_chunks(pool, &grid, keys, config)?;
    let count_ns = elapsed(start);

    let cells = grid.cell_count();
    // The counts of every chunk prove that the grid has the cells of the keys.
    reduce_counts(pool, cells, &rows)?;
    let chunks: Vec<&[K]> = keys.chunks(config.chunk_keys()).collect();
    let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
    let offsets = WorkerOffsets::new(cells, &rows, &lengths)?;
    let cell_of = |key: K| grid.cell_of(key);
    let mut scattered = keys.to_vec();
    let start = Instant::now();
    scatter_chunks(pool, &chunks, &offsets, cell_of, &mut scattered)?;
    let scatter_ns = elapsed(start);

    let mut expected = keys.to_vec();
    scatter(&chunks, &offsets, cell_of, &mut expected)?;
    let same = |(left, right): (&K, &K)| left.key_bits() == right.key_bits();
    if !copied.iter().zip(keys).all(same) || !scattered.iter().zip(&expected).all(same) {
        return Err(ContractViolation::InvalidLeaves);
    }
    Ok(MemoryPasses {
        read_ns,
        copy_ns,
        count_ns,
        scatter_ns,
    })
}

fn elapsed(start: Instant) -> u64 {
    // 2^64 ns are more than 500 years.
    start.elapsed().as_nanos() as u64
}
