use std::num::NonZeroUsize;
use std::ops::Range;

use crate::{
    check_node, choose_split, max_union_cells, quantile_candidates, radix_candidates,
    reference_sort, reserve_scratch, sample_keys, scatter, BinOffsets, BlockGrid, Bounds, Buffer,
    Buffers, ContractViolation, CostModel, Histogram, LeafReason, MemoryBudget, MemoryPlan,
    Partition, Region, SortConfig, SortKey, TargetLoad, WorkerOffsets, MAX_DIGIT_BITS,
};

/// Sizes of the quantile and radix grids (METHOD.md, Section 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fallback {
    /// Number of keys of the sample that gives the quantiles.
    pub sample_keys: usize,
    /// Number of quantile bins. Below 2, there is no quantile boundary.
    pub quantile_bins: usize,
    /// Width of the radix digit, clamped to `1..=MAX_DIGIT_BITS`.
    pub digit_bits: u32,
}

/// Everything that determines how [`sort_block`] splits a block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockSettings {
    pub config: SortConfig,
    /// Score of the splits. Its `workers` are also the workers of the target load.
    pub model: CostModel,
    /// Factor k of the target load.
    pub overdecomposition: NonZeroUsize,
    /// Tolerance of the overload limit.
    pub tolerance_percent: u32,
    /// Without a fallback, only the union grid and its groups of cells compete.
    pub fallback: Option<Fallback>,
    pub budget: MemoryBudget,
}

impl BlockSettings {
    /// Memory plan of a block of `keys` keys, for the largest grid that these settings can build.
    /// `None` when a size does not fit in `usize`.
    pub fn memory_plan<K: SortKey>(&self, keys: usize) -> Option<MemoryPlan<K>> {
        let mut cells = max_union_cells(&self.config)?;
        if let Some(fallback) = self.fallback {
            // A grid has at most one cell per candidate, and one more per region.
            let digits = 1_usize << fallback.digit_bits.clamp(1, MAX_DIGIT_BITS);
            let candidates = fallback.quantile_bins.max(digits);
            cells = cells.max(candidates.checked_add(Region::ALL.len())?);
        }
        MemoryPlan::new(keys, &self.config, cells)
    }

    fn target(&self, keys: usize) -> TargetLoad {
        TargetLoad::new(
            keys as u64,
            self.model.workers,
            self.overdecomposition,
            self.tolerance_percent,
        )
    }
}

/// A finished leaf of [`sort_block`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockLeaf {
    /// Final positions of the keys of the leaf.
    pub range: Range<usize>,
    pub depth: usize,
    pub reason: LeafReason,
}

/// Totals of one call of [`sort_block`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockStats {
    /// Number of nodes that were split.
    pub splits: usize,
    /// Keys copied from the scratch to the primary array. This is R in Lemma 8.
    pub copied_keys: usize,
}

/// Sort a block on the calling thread with the recursion of METHOD.md, Section 7.
///
/// The output has the bits of [`reference_sort`]. `on_leaf` receives every leaf in position order, as
/// soon as its keys are at their final positions. The leaves cover the block exactly once, and an empty
/// block is one empty leaf.
///
/// When the scratch does not fit in the budget or is not available, the block is one
/// [`LeafReason::MemoryBudget`] leaf. This is not an error. A [`ContractViolation`] is a defect in RALPS.
/// After one, the order and the multiset of `keys` are not specified.
pub fn sort_block<K: SortKey>(
    keys: &mut [K],
    settings: &BlockSettings,
    mut on_leaf: impl FnMut(BlockLeaf),
) -> Result<BlockStats, ContractViolation> {
    let range = 0..keys.len();
    let bounds = Bounds::of(keys);
    let scratch = match check_node(&bounds, keys.len(), 0, &settings.config) {
        Some(reason) => Err(reason),
        None => settings
            .memory_plan(keys.len())
            .ok_or(LeafReason::MemoryBudget)
            .and_then(|plan| reserve_scratch(&plan, settings.budget, keys[0])),
    };
    let mut scratch = match scratch {
        Ok(scratch) => scratch,
        Err(reason) => {
            if reason.needs_sort() {
                reference_sort(keys);
            }
            on_leaf(BlockLeaf {
                range,
                depth: 0,
                reason,
            });
            return Ok(BlockStats::default());
        }
    };
    let mut recursion = Recursion {
        target: settings.target(keys.len()),
        buffers: Buffers::new(keys, &mut scratch)?,
        settings,
        finished: 0,
        stats: BlockStats::default(),
        on_leaf: &mut on_leaf,
    };
    recursion.expand(&bounds, range.clone(), 0)?;
    if recursion.finished != range.end {
        return Err(ContractViolation::InvalidLeaves);
    }
    Ok(recursion.stats)
}

struct Recursion<'a, K> {
    buffers: Buffers<'a, K>,
    settings: &'a BlockSettings,
    /// Target load of the whole block.
    target: TargetLoad,
    /// The keys before this position are sorted and in the primary array.
    finished: usize,
    stats: BlockStats,
    on_leaf: &'a mut dyn FnMut(BlockLeaf),
}

impl<K: SortKey> Recursion<'_, K> {
    /// Process the node of `range`, whose keys are in the buffer of `depth`.
    fn visit(&mut self, range: Range<usize>, depth: usize) -> Result<(), ContractViolation> {
        let keys = self
            .buffers
            .keys_mut(Buffer::at_depth(depth), range.clone())
            .ok_or(ContractViolation::InvalidLeaves)?;
        let bounds = Bounds::of(keys);
        match check_node(&bounds, keys.len(), depth, &self.settings.config) {
            Some(reason) => self.finish(range, depth, reason),
            None => self.expand(&bounds, range, depth),
        }
    }

    /// Split a node and process its children in position order, or finish it as a leaf.
    fn expand(
        &mut self,
        bounds: &Bounds<K>,
        range: Range<usize>,
        depth: usize,
    ) -> Result<(), ContractViolation> {
        let (source, output) = self
            .buffers
            .scatter_pair(Buffer::at_depth(depth), range.clone())
            .ok_or(ContractViolation::InvalidLeaves)?;
        let bins = match split_node(source, output, bounds, self.settings, &self.target)? {
            Ok(bins) => bins,
            Err(reason) => return self.finish(range, depth, reason),
        };
        self.stats.splits += 1;
        for pair in bins.positions().windows(2) {
            if pair[0] < pair[1] {
                self.visit(range.start + pair[0]..range.start + pair[1], depth + 1)?;
            }
        }
        Ok(())
    }

    /// Sort a leaf if needed and put its keys in the primary array.
    fn finish(
        &mut self,
        range: Range<usize>,
        depth: usize,
        reason: LeafReason,
    ) -> Result<(), ContractViolation> {
        let buffer = Buffer::at_depth(depth);
        let keys = self
            .buffers
            .keys_mut(buffer, range.clone())
            .filter(|_| range.start == self.finished)
            .ok_or(ContractViolation::InvalidLeaves)?;
        if reason.needs_sort() {
            reference_sort(keys);
        }
        self.stats.copied_keys += self
            .buffers
            .publish(buffer, range.clone())
            .ok_or(ContractViolation::InvalidLeaves)?;
        self.finished = range.end;
        (self.on_leaf)(BlockLeaf {
            range,
            depth,
            reason,
        });
        Ok(())
    }
}

/// A grid with its exact counts in each chunk.
struct Profile<K> {
    grid: BlockGrid<K>,
    rows: Vec<Histogram>,
}

impl<K: SortKey> Profile<K> {
    /// Count every chunk. Return the profile and the counts of the whole node.
    fn count(grid: BlockGrid<K>, chunks: &[&[K]]) -> Result<(Self, Histogram), ContractViolation> {
        let rows = chunks
            .iter()
            .map(|chunk| Histogram::count(&grid, chunk))
            .collect::<Result<Vec<_>, _>>()?;
        let mut total = Histogram::count(&grid, &[])?;
        for row in &rows {
            total = total.merge(row)?;
        }
        Ok((Self { grid, rows }, total))
    }
}

/// Choose a split of the node and scatter its keys from `source` to `output`, or return why the node is
/// a leaf. Only the offsets of the bins are kept for the children.
fn split_node<K: SortKey>(
    source: &[K],
    output: &mut [K],
    bounds: &Bounds<K>,
    settings: &BlockSettings,
    block_target: &TargetLoad,
) -> Result<Result<BinOffsets, LeafReason>, ContractViolation> {
    let config = &settings.config;
    let chunks: Vec<&[K]> = source.chunks(config.chunk_keys()).collect();
    let (union, total) = Profile::count(BlockGrid::union(bounds, config), &chunks)?;
    let counts = total.counts();
    let mut partitions = vec![
        Partition::cells(counts),
        Partition::nested(counts, &union.grid, &BlockGrid::linear(bounds, config))?,
        Partition::nested(counts, &union.grid, &BlockGrid::geometric(bounds, config))?,
        Partition::coalesce(counts, &settings.target(source.len()))?,
    ];
    let grid_partitions = partitions.len();
    let mut profiles = vec![union];
    let mut choice = choose_split(&settings.model, &partitions);

    if let Some(fallback) = settings.fallback {
        // A refused split leaves the whole node as one task.
        let largest = match choice {
            Ok((index, _)) => partitions[index].counts().iter().copied().max(),
            Err(_) => Some(source.len() as u64),
        };
        if largest.is_some_and(|keys| block_target.is_overloaded(keys)) {
            let sample = sample_keys(source, fallback.sample_keys);
            for candidates in [
                quantile_candidates(&sample, fallback.quantile_bins),
                radix_candidates(bounds, fallback.digit_bits),
            ] {
                let grid = BlockGrid::from_candidates(bounds, &candidates);
                let (profile, total) = Profile::count(grid, &chunks)?;
                partitions.push(Partition::cells(total.counts()));
                profiles.push(profile);
            }
            choice = choose_split(&settings.model, &partitions);
        }
    }
    let index = match choice {
        Ok((index, _)) => index,
        Err(reason) => return Ok(Err(reason)),
    };
    // The first partitions all group the cells of the union grid. Each fallback grid has its own. The
    // candidates that are not chosen are released before the offsets are allocated.
    let Profile { grid, rows } = profiles.swap_remove((index + 1).saturating_sub(grid_partitions));
    let partition = partitions.swap_remove(index);
    drop((profiles, partitions, total));

    let rows = rows
        .iter()
        .map(|row| partition.group(row.counts()))
        .collect::<Result<Vec<_>, _>>()?;
    let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
    let offsets = WorkerOffsets::new(partition.bin_count(), &rows, &lengths)?;
    let bin_of = |key: K| partition.bin_of_cell(grid.cell_of(key)?);
    scatter(&chunks, &offsets, bin_of, output)?;
    Ok(Ok(offsets.bins().clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SortParameters;

    fn settings() -> BlockSettings {
        let parameters = SortParameters {
            grid_intervals: 16,
            small_node_keys: 16,
            chunk_keys: 64,
            max_depth: 8,
        };
        BlockSettings {
            config: parameters.validate().unwrap(),
            model: CostModel {
                workers: NonZeroUsize::new(2).unwrap(),
                ..CostModel::default()
            },
            overdecomposition: NonZeroUsize::MIN,
            tolerance_percent: 10,
            fallback: None,
            budget: MemoryBudget::Unlimited,
        }
    }

    #[test]
    fn a_leaf_out_of_position_order_is_an_error() {
        let settings = settings();
        let (mut keys, mut scratch) = ([4_u32, 3, 2, 1], [0; 4]);
        let mut finished = Vec::new();
        let mut on_leaf = |leaf: BlockLeaf| finished.push(leaf.range);
        let mut recursion = Recursion {
            target: settings.target(4),
            buffers: Buffers::new(&mut keys, &mut scratch).unwrap(),
            settings: &settings,
            finished: 0,
            stats: BlockStats::default(),
            on_leaf: &mut on_leaf,
        };
        assert_eq!(recursion.finish(0..2, 0, LeafReason::Small), Ok(()));
        for range in [0..2, 1..4, 3..4, 2..5] {
            let result = recursion.finish(range, 0, LeafReason::Small);
            assert_eq!(result, Err(ContractViolation::InvalidLeaves));
        }
        assert_eq!(recursion.finish(2..4, 0, LeafReason::Small), Ok(()));
        assert_eq!(finished, [0..2, 2..4]);
        assert_eq!(keys, [3, 4, 1, 2]);
    }

    #[test]
    fn cells_are_coalesced_for_the_target_of_the_node() {
        let settings = settings();
        let keys: Vec<u32> = (0..1_000).map(|index| index * 7_919 % 1_009).collect();
        let mut output = keys.clone();
        // This node is a small part of its block, so the block target would merge all its cells.
        let block_target = settings.target(1_000_000);
        let bounds = Bounds::of(&keys);
        let bins = split_node(&keys, &mut output, &bounds, &settings, &block_target);
        let bins = bins.unwrap().unwrap();
        // Two workers get one bin each, plus the cells that do not fit in the limit of 550 keys.
        let sizes: Vec<usize> = bins
            .positions()
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .collect();
        assert!((2..=3).contains(&sizes.len()), "{sizes:?}");
        assert!(sizes.iter().all(|&size| size <= 550), "{sizes:?}");
    }
}
