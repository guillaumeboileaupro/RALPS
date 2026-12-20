use ralps_core::ContractViolation;
use rayon::prelude::*;

use crate::CpuPool;

/// Number of cells that one task adds. The part of one row then takes 1 KiB, and the 511 cells of one
/// region with the default configuration give four tasks. This value is not calibrated, and it does not
/// change the result.
const TASK_CELLS: usize = 128;

/// Add the counts of every chunk cell by cell, on the workers of `pool` (R05, R10).
///
/// `rows` has one row of `cells` counts per chunk, such as the result of [`crate::count_chunks`]. The
/// result is the exact number of keys of the node in each cell, in ascending cell order. Without rows,
/// every count is 0. The rows are kept, because the scatter offsets need them.
///
/// Each task owns a range of cells of the result and adds this range of every row. The workers write
/// disjoint parts of one array of `cells` counters, so the reduction needs no other counter.
///
/// The result and the error do not depend on the number of workers or on the order of the rows:
///
/// - A row with another number of cells returns [`ContractViolation::CountMismatch`]. This is checked
///   for every row before any addition.
/// - Otherwise, a sum that does not fit in `u64` returns [`ContractViolation::ArithmeticOverflow`].
pub fn reduce_counts<R: AsRef<[u64]> + Sync>(
    pool: &CpuPool,
    cells: usize,
    rows: &[R],
) -> Result<Vec<u64>, ContractViolation> {
    if rows.iter().any(|row| row.as_ref().len() != cells) {
        return Err(ContractViolation::CountMismatch);
    }
    let mut totals = vec![0_u64; cells];
    pool.run(|| {
        totals
            .par_chunks_mut(TASK_CELLS)
            .enumerate()
            .try_for_each(|(task, part)| {
                let start = task * TASK_CELLS;
                for row in rows {
                    let counts = &row.as_ref()[start..start + part.len()];
                    for (total, &count) in part.iter_mut().zip(counts) {
                        *total = total
                            .checked_add(count)
                            .ok_or(ContractViolation::ArithmeticOverflow)?;
                    }
                }
                Ok(())
            })
    })?;
    Ok(totals)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::num::NonZeroUsize;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;
    use std::thread::{self, ThreadId};
    use std::time::{Duration, Instant};

    use super::*;

    /// A row that records the threads that read it. After the check of its length, each read waits until
    /// four tasks have started.
    struct WatchedRow {
        counts: Vec<u64>,
        reads: AtomicUsize,
        workers: Mutex<HashSet<ThreadId>>,
        deadline: Instant,
    }

    impl AsRef<[u64]> for WatchedRow {
        fn as_ref(&self) -> &[u64] {
            if self.reads.fetch_add(1, Ordering::SeqCst) > 0 {
                self.workers.lock().unwrap().insert(thread::current().id());
                while self.reads.load(Ordering::SeqCst) < 5 && Instant::now() < self.deadline {
                    thread::yield_now();
                }
            }
            &self.counts
        }
    }

    #[test]
    fn ranges_of_cells_are_added_at_the_same_time_by_the_given_pool() {
        let pool = CpuPool::new(NonZeroUsize::new(4).unwrap()).unwrap();
        let cells = 3 * TASK_CELLS + 1;
        let row = WatchedRow {
            counts: (0..cells as u64).collect(),
            reads: AtomicUsize::new(0),
            workers: Mutex::new(HashSet::new()),
            // A sequential execution waits until this time and then fails.
            deadline: Instant::now() + Duration::from_secs(20),
        };
        let rows = [row];
        assert_eq!(reduce_counts(&pool, cells, &rows).unwrap(), rows[0].counts);
        assert_eq!(rows[0].reads.load(Ordering::SeqCst), 5);
        let own = pool.run(|| rayon::broadcast(|_| thread::current().id()));
        let workers = rows[0].workers.lock().unwrap();
        assert_eq!(*workers, own.into_iter().collect());
    }
}
