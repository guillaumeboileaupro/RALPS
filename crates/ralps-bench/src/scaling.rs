use std::cell::Cell;
use std::error::Error;
use std::fmt;
use std::num::NonZeroUsize;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use ralps_core::{
    check_sorted, open_block, reference_sort, BlockGrid, BlockLeaf, BlockNode, BlockSettings,
    Bounds, Buffers, ContractViolation, Histogram, NodeSteps, OracleMismatch, Sequential,
    SortConfig, SortKey, WorkerOffsets,
};
use ralps_cpu::{CpuPool, PoolError};
use rayon::slice::ParallelSliceMut;

use crate::random::SplitMix64;

/// One way to sort a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sorter {
    /// The unstable sort of the Rust standard library, on one thread.
    Reference,
    /// The recursion of `ralps-core`, on one thread and without a pool.
    Sequential,
    /// The recursion of `ralps-cpu` on a pool with this number of workers.
    Parallel(NonZeroUsize),
    /// `par_sort_unstable_by` of Rayon with [`SortKey::total_order`], on a pool with this number of workers: the
    /// parallel standard sort (P13.6).
    Rayon(NonZeroUsize),
    /// [`ralps_cpu::samplesort`] on a pool with this number of workers (P14.3).
    Samplesort(NonZeroUsize),
}

impl fmt::Display for Sorter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reference => f.write_str("std"),
            Self::Sequential => f.write_str("sequential"),
            Self::Parallel(workers) => write!(f, "parallel-{workers}"),
            Self::Rayon(workers) => write!(f, "rayon-{workers}"),
            Self::Samplesort(workers) => write!(f, "samplesort-{workers}"),
        }
    }
}

/// Times and recursion of one sorter on one input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measurement {
    pub sorter: Sorter,
    /// Time of each measured repetition, in the order of the repetitions.
    pub elapsed_ns: Vec<u64>,
    /// Number of split nodes. 0 for [`Sorter::Reference`] and [`Sorter::Rayon`].
    pub splits: usize,
    /// Number of leaves. 1 for [`Sorter::Reference`] and [`Sorter::Rayon`].
    pub leaves: usize,
    /// Keys of the largest leaf that needs a sort. 0 for [`Sorter::Samplesort`], which does not record it.
    pub largest_sorted_leaf: usize,
}

/// Why [`measure`] gives no result.
#[derive(Debug)]
#[non_exhaustive]
pub enum ScalingError {
    Pool(PoolError),
    Internal(ContractViolation),
    /// A sorter returned a wrong output.
    WrongOutput(Sorter),
    /// The output of the reference sort is wrong, so nothing can be compared with it.
    WrongReference(OracleMismatch),
    /// The output of a profiled recursion is wrong.
    WrongProfile(OracleMismatch),
}

impl fmt::Display for ScalingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pool(_) => f.write_str("a pool could not be created"),
            Self::Internal(_) => f.write_str("a sort broke an internal contract"),
            Self::WrongOutput(sorter) => write!(f, "the output of {sorter} is wrong"),
            Self::WrongReference(_) => f.write_str("the output of the reference sort is wrong"),
            Self::WrongProfile(_) => f.write_str("the output of a profiled recursion is wrong"),
        }
    }
}

impl Error for ScalingError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Pool(error) => Some(error),
            Self::Internal(error) => Some(error),
            Self::WrongOutput(_) => None,
            Self::WrongReference(error) | Self::WrongProfile(error) => Some(error),
        }
    }
}

/// Time each sorter on copies of `keys`, with the same `settings` for every number of workers.
///
/// Each round runs every sorter once, in an order that depends only on `seed` and the round. The first
/// `warmups` rounds are not kept. The time includes the scratch allocation and the whole recursion, and
/// excludes the copy of the input, the start of the pool and the check of the output.
///
/// Every output, also in the warm-up rounds, must have the bits of the reference output, which the oracle
/// checks first. A wrong output is an error, so a [`Measurement`] has only valid runs.
pub fn measure<K: SortKey>(
    keys: &[K],
    settings: &BlockSettings,
    sorters: &[Sorter],
    warmups: usize,
    repetitions: usize,
    seed: u64,
) -> Result<Vec<Measurement>, ScalingError> {
    let mut expected = keys.to_vec();
    reference_sort(&mut expected);
    check_sorted(keys, &expected).map_err(ScalingError::WrongReference)?;
    let mut runs = sorters
        .iter()
        .map(|&sorter| Run::new(sorter, keys, settings))
        .collect::<Result<Vec<_>, _>>()?;
    let mut random = SplitMix64::new(seed);
    let mut order: Vec<usize> = (0..runs.len()).collect();
    let mut work = keys.to_vec();
    for round in 0..warmups + repetitions {
        shuffle(&mut order, &mut random);
        for &index in &order {
            let run = &mut runs[index];
            let elapsed = time_sort(keys, &expected, &mut work, |work| {
                run.sort(work, settings, |_| {}).map(|_| ())
            })?;
            let elapsed = elapsed.ok_or(ScalingError::WrongOutput(run.measurement.sorter))?;
            if round >= warmups {
                // 2^64 ns are more than 500 years.
                run.measurement.elapsed_ns.push(elapsed.as_nanos() as u64);
            }
        }
    }
    Ok(runs.into_iter().map(|run| run.measurement).collect())
}

/// Copy `keys` to `work`, sort `work` and return the time of the sort alone. `None` when the result does not
/// have the bits of `expected`.
fn time_sort<K: SortKey>(
    keys: &[K],
    expected: &[K],
    work: &mut [K],
    sort: impl FnOnce(&mut [K]) -> Result<(), ScalingError>,
) -> Result<Option<Duration>, ScalingError> {
    work.copy_from_slice(keys);
    let start = Instant::now();
    sort(work)?;
    let elapsed = start.elapsed();
    let same = |(output, expected): (&K, &K)| output.key_bits() == expected.key_bits();
    Ok(work.iter().zip(expected).all(same).then_some(elapsed))
}

/// Splits of one sort, and the leaves of a samplesort.
struct SortCounts {
    splits: usize,
    sample_leaves: Option<usize>,
}

/// A sorter with its pool.
struct Run {
    pool: Option<CpuPool>,
    measurement: Measurement,
}

impl Run {
    /// Start the pool and record the recursion, which does not change between the repetitions.
    fn new<K: SortKey>(
        sorter: Sorter,
        keys: &[K],
        settings: &BlockSettings,
    ) -> Result<Self, ScalingError> {
        let pool = match sorter {
            Sorter::Parallel(workers) | Sorter::Rayon(workers) | Sorter::Samplesort(workers) => {
                Some(CpuPool::new(workers).map_err(ScalingError::Pool)?)
            }
            _ => None,
        };
        let measurement = Measurement {
            sorter,
            elapsed_ns: Vec::new(),
            splits: 0,
            leaves: 0,
            largest_sorted_leaf: 0,
        };
        let mut run = Self { pool, measurement };
        let leaves = Mutex::new((0, 0));
        let counts = run.sort(&mut keys.to_vec(), settings, |leaf| {
            let mut leaves = leaves.lock().expect("no callback panics");
            leaves.0 += 1;
            if leaf.reason.needs_sort() {
                leaves.1 = leaf.range.len().max(leaves.1);
            }
        })?;
        run.measurement.splits = counts.splits;
        (run.measurement.leaves, run.measurement.largest_sorted_leaf) =
            leaves.into_inner().expect("no callback panics");
        if let Some(sample_leaves) = counts.sample_leaves {
            run.measurement.leaves = sample_leaves;
        }
        if matches!(sorter, Sorter::Reference | Sorter::Rayon(_)) {
            run.measurement.leaves = 1;
            run.measurement.largest_sorted_leaf = keys.len();
        }
        Ok(run)
    }

    /// Sort `keys` and return the number of splits, with the leaves of the samplesort, which has no callback.
    fn sort<K: SortKey>(
        &self,
        keys: &mut [K],
        settings: &BlockSettings,
        on_leaf: impl Fn(BlockLeaf) + Sync,
    ) -> Result<SortCounts, ScalingError> {
        let splits = |splits| SortCounts {
            splits,
            sample_leaves: None,
        };
        let stats = match (&self.pool, self.measurement.sorter) {
            (Some(pool), Sorter::Rayon(_)) => {
                pool.run(|| keys.par_sort_unstable_by(K::total_order));
                return Ok(splits(0));
            }
            (Some(pool), Sorter::Samplesort(_)) => {
                let stats =
                    ralps_cpu::samplesort(pool, keys, settings).map_err(ScalingError::Internal)?;
                return Ok(SortCounts {
                    splits: stats.splits,
                    sample_leaves: Some(stats.leaves),
                });
            }
            (Some(pool), _) => ralps_cpu::sort_block(pool, keys, settings, on_leaf),
            (None, Sorter::Reference) => {
                reference_sort(keys);
                return Ok(splits(0));
            }
            (None, _) => ralps_core::sort_block(keys, settings, on_leaf),
        };
        Ok(splits(stats.map_err(ScalingError::Internal)?.splits))
    }
}

/// Times of the passes of one root split on the calling thread.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RootSplit {
    /// The whole split, without the allocation of the scratch.
    pub total_ns: u64,
    pub bounds_ns: u64,
    /// Every counting pass. The fallback grids add two passes when they are needed.
    pub count_ns: u64,
    pub count_passes: u64,
    /// 0 when the root is a leaf.
    pub scatter_ns: u64,
}

/// Time the passes of the first split of a copy of `keys`. Without a scratch or for a root that is not
/// profiled, such as a constant block, the result is zero.
pub fn time_root_split<K: SortKey>(
    keys: &[K],
    settings: &BlockSettings,
) -> Result<RootSplit, ScalingError> {
    let mut keys = keys.to_vec();
    let plan = || settings.memory_plan(keys.len());
    let Ok(mut scratch) = open_block(&keys, &Bounds::of(&keys), settings, plan) else {
        return Ok(RootSplit::default());
    };
    let target = settings.target(keys.len());
    let steps = TimedSteps::default();
    let buffers = Buffers::new(&mut keys, &mut scratch).map_err(ScalingError::Internal)?;
    let mut root = BlockNode::root(buffers);
    let start = Instant::now();
    let split = root.split(None, settings, &target, &steps);
    let total = start.elapsed();
    split.map_err(ScalingError::Internal)?.ok();
    let nanoseconds = |time: Duration| time.as_nanos() as u64;
    Ok(RootSplit {
        total_ns: nanoseconds(total),
        bounds_ns: nanoseconds(steps.bounds.get()),
        count_ns: nanoseconds(steps.count.get()),
        count_passes: steps.count_passes.get(),
        scatter_ns: nanoseconds(steps.scatter.get()),
    })
}

/// The sequential steps, with the time spent in each one.
#[derive(Default)]
pub struct TimedSteps {
    pub bounds: Cell<Duration>,
    pub count: Cell<Duration>,
    pub count_passes: Cell<u64>,
    pub scatter: Cell<Duration>,
}

pub fn timed<R>(time: &Cell<Duration>, step: impl FnOnce() -> R) -> R {
    let start = Instant::now();
    let result = step();
    time.set(time.get() + start.elapsed());
    result
}

impl NodeSteps for TimedSteps {
    fn bounds<K: SortKey>(&self, keys: &[K]) -> Bounds<K> {
        timed(&self.bounds, || Sequential.bounds(keys))
    }

    fn count<K: SortKey>(
        &self,
        grid: &BlockGrid<K>,
        keys: &[K],
        config: &SortConfig,
    ) -> Result<(Vec<Histogram>, Vec<u64>), ContractViolation> {
        self.count_passes.set(self.count_passes.get() + 1);
        timed(&self.count, || Sequential.count(grid, keys, config))
    }

    fn scatter<K: SortKey>(
        &self,
        chunks: &[&[K]],
        offsets: &WorkerOffsets,
        bin_of: impl Fn(K) -> Result<usize, ContractViolation> + Sync,
        output: &mut [K],
    ) -> Result<(), ContractViolation> {
        timed(&self.scatter, || {
            Sequential.scatter(chunks, offsets, bin_of, output)
        })
    }
}

/// Fisher-Yates shuffle.
fn shuffle(order: &mut [usize], random: &mut SplitMix64) {
    for last in (1..order.len()).rev() {
        let other = random.up_to(last as u64);
        order.swap(last, other as usize);
    }
}

/// First quartile, median and third quartile, with linear interpolation between the sorted values. `None`
/// without values.
pub fn quartiles(values: &[u64]) -> Option<[f64; 3]> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let last = sorted.len().checked_sub(1)?;
    Some([1, 2, 3].map(|quarter| {
        let position = (last * quarter) as f64 / 4.0;
        let low = sorted[position.floor() as usize] as f64;
        let high = sorted[position.ceil() as usize] as f64;
        low + (high - low) * position.fract()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sort_receives_the_input_and_its_output_is_checked() {
        let keys = [3_u32, 1, 2];
        // The previous output is sorted, which would make the next sort too easy.
        let mut work = [1, 2, 3];
        for _ in 0..2 {
            let time = time_sort(&keys, &[1, 2, 3], &mut work, |work| {
                assert_eq!(work, keys);
                work.sort_unstable();
                Ok(())
            });
            assert!(time.unwrap().is_some());
        }
        let time = time_sort(&keys, &[1, 2, 3], &mut work, |_| Ok(()));
        assert_eq!(time.unwrap(), None);
        // Equal numbers with other bits are a wrong output.
        let time = time_sort(&[-0.0_f64], &[0.0], &mut [1.0], |_| Ok(()));
        assert_eq!(time.unwrap(), None);
    }
}
