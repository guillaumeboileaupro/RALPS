use std::cell::Cell;
use std::hint::black_box;
use std::time::{Duration, Instant};

use ralps_core::{
    check_sorted, open_block, scatter, sort_single_leaf, BlockGrid, BlockNode, BlockSettings,
    BlockStats, Bounds, Buffers, ContractViolation, Histogram, Partition, SortKey, TargetLoad,
    WorkerOffsets,
};

use crate::scaling::{timed, TimedSteps};
use crate::ScalingError;

/// Time of each part of a whole recursion on the calling thread. The parts do not overlap.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RecursionProfile {
    /// The whole sort, with the allocation of the scratch.
    pub total_ns: u64,
    pub bounds_ns: u64,
    pub count_ns: u64,
    pub scatter_ns: u64,
    /// The rest of the splits: grids, partitions, score and offsets.
    pub planning_ns: u64,
    /// Leaf sorts and copies of the leaves to the primary array.
    pub leaves_ns: u64,
    pub splits: u64,
    pub count_passes: u64,
    pub leaves: u64,
}

/// Sort a copy of `keys` with the recursion of [`ralps_core::sort_block`] and time its parts. The oracle
/// checks the output after the measurement.
///
/// Each node reads the clock a few times, so the total is slightly larger than without a profile.
pub fn time_recursion<K: SortKey>(
    keys: &[K],
    settings: &BlockSettings,
) -> Result<RecursionProfile, ScalingError> {
    let mut output = keys.to_vec();
    let recursion = TimedRecursion {
        settings,
        target: settings.target(keys.len()),
        steps: TimedSteps::default(),
        split: Cell::default(),
        leaf: Cell::default(),
        splits: Cell::default(),
        leaves: Cell::default(),
    };
    let start = Instant::now();
    let root_bounds = Cell::default();
    let bounds = timed(&root_bounds, || Bounds::of(&output));
    let plan = || settings.memory_plan(keys.len());
    match open_block(&output, &bounds, settings, plan) {
        Ok(mut scratch) => {
            let buffers = Buffers::new(&mut output, &mut scratch);
            let sorted =
                buffers.and_then(|buffers| recursion.sort(BlockNode::root(buffers), Some(bounds)));
            sorted.map_err(ScalingError::Internal)?;
        }
        Err(reason) => {
            timed(&recursion.leaf, || sort_single_leaf(&mut output, reason));
            recursion.leaves.set(1);
        }
    }
    let total = start.elapsed();
    check_sorted(keys, &output).map_err(ScalingError::WrongProfile)?;
    let steps = &recursion.steps;
    let (bounds, count, scatter) = (steps.bounds.get(), steps.count.get(), steps.scatter.get());
    let planning = recursion.split.get() - bounds - count - scatter;
    Ok(RecursionProfile {
        total_ns: nanoseconds(total),
        bounds_ns: nanoseconds(root_bounds.get() + bounds),
        count_ns: nanoseconds(count),
        scatter_ns: nanoseconds(scatter),
        planning_ns: nanoseconds(planning),
        leaves_ns: nanoseconds(recursion.leaf.get()),
        splits: recursion.splits.get(),
        count_passes: steps.count_passes.get(),
        leaves: recursion.leaves.get(),
    })
}

struct TimedRecursion<'a> {
    settings: &'a BlockSettings,
    target: TargetLoad,
    steps: TimedSteps,
    /// Every split, with its steps, also when the node becomes a leaf.
    split: Cell<Duration>,
    leaf: Cell<Duration>,
    splits: Cell<u64>,
    leaves: Cell<u64>,
}

impl TimedRecursion<'_> {
    /// The same recursion as `BlockNode::sort`, with other steps.
    fn sort<K: SortKey>(
        &self,
        mut node: BlockNode<'_, K>,
        bounds: Option<Bounds<K>>,
    ) -> Result<(), ContractViolation> {
        let split = timed(&self.split, || {
            node.split(bounds, self.settings, &self.target, &self.steps)
        });
        match split? {
            Err(reason) => {
                self.leaves.set(self.leaves.get() + 1);
                let mut stats = BlockStats::default();
                timed(&self.leaf, || node.finish(reason, &mut stats, &mut |_| {}))
            }
            Ok(bins) => {
                self.splits.set(self.splits.get() + 1);
                node.into_children()
                    .for_each_child(bins.positions(), |child| self.sort(child, None))
            }
        }
    }
}

/// Times of the parts of one count and one scatter of a whole block on its union grid, with one bin per
/// cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kernels {
    pub cells: usize,
    /// Read every key and add its bits.
    pub read_ns: u64,
    /// Find the cell of every key, without writing anything.
    pub search_ns: u64,
    /// The count of the recursion: a search and an increment.
    pub count_ns: u64,
    /// Find the bin of every cell, when the cells are already known.
    pub bin_ns: u64,
    /// Copy every key to its position, when the bins are already known.
    pub place_ns: u64,
    /// The scatter of the recursion: both searches and the copy.
    pub scatter_ns: u64,
}

/// Time the parts of a split on the calling thread. The chunks are those of `settings`.
pub fn time_kernels<K: SortKey>(
    keys: &[K],
    settings: &BlockSettings,
) -> Result<Kernels, ScalingError> {
    kernels(keys, settings).map_err(ScalingError::Internal)
}

fn kernels<K: SortKey>(keys: &[K], settings: &BlockSettings) -> Result<Kernels, ContractViolation> {
    let grid = BlockGrid::union(&Bounds::of(keys), &settings.config);
    let (read_ns, _) = time(|| {
        keys.iter()
            .fold(0_u64, |sum, key| sum.wrapping_add(key.to_ordered()))
    });
    let (search_ns, found) = time(|| -> Result<usize, ContractViolation> {
        let mut sum = 0_usize;
        for &key in keys {
            sum = sum.wrapping_add(grid.cell_of(key)?);
        }
        Ok(sum)
    });
    found?;
    let (count_ns, counts) = time(|| Histogram::count(&grid, keys));
    let partition = Partition::cells(counts?.counts());

    let chunks: Vec<&[K]> = keys.chunks(settings.config.chunk_keys()).collect();
    let rows = chunks
        .iter()
        .map(|chunk| Histogram::count(&grid, chunk))
        .collect::<Result<Vec<_>, _>>()?;
    let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
    let offsets = WorkerOffsets::new(grid.cell_count(), &rows, &lengths)?;
    let cells = keys
        .iter()
        .map(|&key| grid.cell_of(key))
        .collect::<Result<Vec<_>, _>>()?;
    let mut bins = vec![0; keys.len()];
    let (bin_ns, found) = time(|| -> Result<(), ContractViolation> {
        for (bin, &cell) in bins.iter_mut().zip(&cells) {
            *bin = partition.bin_of_cell(cell)?;
        }
        Ok(())
    });
    found?;

    // Both outputs are written once before, so no time includes the first use of their memory.
    let mut placed = keys.to_vec();
    let mut scattered = keys.to_vec();
    let chunk_keys = settings.config.chunk_keys();
    let (place_ns, ()) = time(|| {
        for (worker, (chunk, bins)) in chunks.iter().zip(bins.chunks(chunk_keys)).enumerate() {
            let mut cursors: Vec<usize> = (0..offsets.bin_count())
                .map(|bin| offsets.range(worker, bin).map_or(0, |range| range.start))
                .collect();
            for (&key, &bin) in chunk.iter().zip(bins) {
                placed[cursors[bin]] = key;
                cursors[bin] += 1;
            }
        }
    });
    let bin_of = |key: K| partition.bin_of_cell(grid.cell_of(key)?);
    let (scatter_ns, done) = time(|| scatter(&chunks, &offsets, bin_of, &mut scattered));
    done?;
    let same = |(left, right): (&K, &K)| left.key_bits() == right.key_bits();
    if !placed.iter().zip(&scattered).all(same) {
        return Err(ContractViolation::InvalidLeaves);
    }
    Ok(Kernels {
        cells: grid.cell_count(),
        read_ns,
        search_ns,
        count_ns,
        bin_ns,
        place_ns,
        scatter_ns,
    })
}

/// Time of a call. Its result is used, so the compiler cannot remove the work.
fn time<R>(work: impl FnOnce() -> R) -> (u64, R) {
    let start = Instant::now();
    let result = black_box(work());
    (nanoseconds(start.elapsed()), result)
}

fn nanoseconds(time: Duration) -> u64 {
    // 2^64 ns are more than 500 years.
    time.as_nanos() as u64
}
