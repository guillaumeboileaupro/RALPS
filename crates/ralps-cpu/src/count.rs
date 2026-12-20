use std::num::NonZeroUsize;

use ralps_core::{BlockGrid, ContractViolation, Histogram, SortConfig, SortKey};
use rayon::prelude::*;

use crate::CpuPool;

/// Count each chunk of a node in its own histogram, on the workers of `pool` (R05, R10).
///
/// The chunks are the consecutive parts of `chunk_keys` keys of `keys`, and the last one can be shorter.
/// The result has one histogram per chunk, in chunk order, as [`ralps_core::WorkerOffsets`] needs. It is
/// the same for every number of workers. Without keys, there is no chunk and no histogram.
///
/// Each task allocates and writes only the histogram of its chunk, so the workers share no counter. The
/// number of counters is the number of chunks times the number of cells, as in
/// [`ralps_core::MemoryPlan`], and does not depend on the number of workers.
///
/// A key outside the bounds of `grid` returns the error of the first chunk that has one, and no
/// histogram.
pub fn count_chunks<K: SortKey>(
    pool: &CpuPool,
    grid: &BlockGrid<K>,
    keys: &[K],
    config: &SortConfig,
) -> Result<Vec<Histogram>, ContractViolation> {
    // The configuration accepts no empty chunk.
    let chunk_keys = NonZeroUsize::new(config.chunk_keys()).unwrap_or(NonZeroUsize::MIN);
    let rows = map_chunks(pool, keys, chunk_keys, |chunk| {
        Histogram::count(grid, chunk)
    });
    // Every chunk is finished here, so the first error does not depend on the schedule.
    rows.into_iter().collect()
}

/// Apply `task` to each chunk on the workers of `pool`, with one task per chunk. The results are in chunk
/// order.
fn map_chunks<K: Sync, R: Send>(
    pool: &CpuPool,
    keys: &[K],
    chunk_keys: NonZeroUsize,
    task: impl Fn(&[K]) -> R + Send + Sync,
) -> Vec<R> {
    pool.run(|| {
        keys.par_chunks(chunk_keys.get())
            .with_max_len(1)
            .map(task)
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn chunks_run_at_the_same_time_on_different_workers() {
        let pool = CpuPool::new(NonZeroUsize::new(4).unwrap()).unwrap();
        let chunk_keys = NonZeroUsize::new(3).unwrap();
        let started = AtomicUsize::new(0);
        // Each task waits for the three others. A sequential execution fails after the deadline.
        let deadline = Instant::now() + Duration::from_secs(20);
        let results = map_chunks(
            &pool,
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
            chunk_keys,
            |chunk| {
                started.fetch_add(1, Ordering::SeqCst);
                while started.load(Ordering::SeqCst) < 4 && Instant::now() < deadline {
                    thread::yield_now();
                }
                (
                    chunk.to_vec(),
                    thread::current().id(),
                    started.load(Ordering::SeqCst),
                )
            },
        );
        let chunks: Vec<&[i32]> = results.iter().map(|(chunk, ..)| &chunk[..]).collect();
        assert_eq!(chunks, [&[0, 1, 2][..], &[3, 4, 5], &[6, 7, 8], &[9]]);
        assert!(results.iter().all(|&(_, _, seen)| seen == 4));
        let workers: HashSet<_> = results.iter().map(|&(_, worker, _)| worker).collect();
        assert_eq!(workers.len(), 4);
        // The tasks run in the given pool, not in the global pool of Rayon.
        let own = pool.run(|| rayon::broadcast(|_| thread::current().id()));
        assert_eq!(workers, own.into_iter().collect());
    }
}
