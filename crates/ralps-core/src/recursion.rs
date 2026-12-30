use std::num::NonZeroUsize;
use std::ops::Range;

use crate::{
    check_node, choose_split, key_order, max_union_cells, order_reason, quantile_candidates,
    radix_candidates, reference_sort, reserve_scratch, sample_keys, scatter, BinOffsets, BlockGrid,
    Bounds, Buffer, Buffers, ContractViolation, CostModel, Histogram, LeafReason, MemoryBudget,
    MemoryPlan, Partition, Region, SortConfig, SortKey, TargetLoad, WorkerOffsets, MAX_DIGIT_BITS,
};

/// Keys of the sample per cell of the grid of [`BlockSettings::sampled_splitters`], as in the matched
/// ablation of P11.3.
pub const SAMPLE_KEYS_PER_CELL: usize = 16;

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
    /// Check, before the bounds of a block, whether it is already in ascending or descending order, and
    /// then finish it as one [`LeafReason::Sorted`] or [`LeafReason::Reversed`] leaf (P13.1; see
    /// [`presorted_leaf`]). Off, the block is split as before.
    pub detect_presorted: bool,
    /// Sort a block of more than one key and at most this many keys with [`reference_sort`], as one
    /// [`LeafReason::Standard`] leaf, before any other check (P13.2; see [`standard_leaf`]). 0 turns it
    /// off, and the block is then sorted as before.
    pub standard_max_keys: usize,
    /// At every node that may be split, also count the grid of sampled splitters: the quantiles of a sample
    /// of [`SAMPLE_KEYS_PER_CELL`] keys per cell, with as many bins as the union grid has cells. Its
    /// partition competes with those of the union grid under the same score (P13.3). Off, only the union
    /// grid and the fallback compete, as before.
    pub sampled_splitters: bool,
}

impl BlockSettings {
    /// Largest number of cells of a grid that these settings can build, or `None` on overflow.
    pub fn max_cells(&self) -> Option<usize> {
        let mut cells = max_union_cells(&self.config)?;
        if self.sampled_splitters {
            // At most one cell per boundary of the sample grid, and one more per region.
            cells = cells.checked_add(Region::ALL.len())?;
        }
        let Some(fallback) = self.fallback else {
            return Some(cells);
        };
        // A grid has at most one cell per candidate, and one more per region.
        let digits = 1_usize << fallback.digit_bits.clamp(1, MAX_DIGIT_BITS);
        let candidates = fallback.quantile_bins.max(digits);
        Some(cells.max(candidates.checked_add(Region::ALL.len())?))
    }

    /// Memory plan of a block of `keys` keys sorted on one thread, for the largest grid that these
    /// settings can build. `None` when a size does not fit in `usize`.
    pub fn memory_plan<K: SortKey>(&self, keys: usize) -> Option<MemoryPlan<K>> {
        MemoryPlan::new(keys, &self.config, self.max_cells()?)
    }

    /// Target load of a block of `keys` keys.
    pub fn target(&self, keys: usize) -> TargetLoad {
        TargetLoad::new(
            keys as u64,
            self.model.workers,
            self.overdecomposition,
            self.tolerance_percent,
        )
    }
}

/// A finished leaf of a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockLeaf {
    /// Final positions of the keys of the leaf.
    pub range: Range<usize>,
    pub depth: usize,
    pub reason: LeafReason,
}

/// Totals of the recursion of a block or of a part of it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockStats {
    /// Number of nodes that were split.
    pub splits: usize,
    /// Keys copied from the scratch to the primary array. This is R in Lemma 8.
    pub copied_keys: usize,
}

/// The passes over the keys of one node that a backend can run in its own way.
///
/// The default methods run on the calling thread. Another implementation must return the same values,
/// so that the recursion does not depend on the backend.
pub trait NodeSteps {
    /// Bounds of the keys.
    fn bounds<K: SortKey>(&self, keys: &[K]) -> Bounds<K> {
        Bounds::of(keys)
    }

    /// Histograms of the consecutive chunks of `config.chunk_keys()` keys, in chunk order, and the counts
    /// of all the keys.
    fn count<K: SortKey>(
        &self,
        grid: &BlockGrid<K>,
        keys: &[K],
        config: &SortConfig,
    ) -> Result<(Vec<Histogram>, Vec<u64>), ContractViolation> {
        let rows = keys
            .chunks(config.chunk_keys())
            .map(|chunk| Histogram::count(grid, chunk))
            .collect::<Result<Vec<_>, _>>()?;
        let mut total = Histogram::count(grid, &[])?;
        for row in &rows {
            total = total.merge(row)?;
        }
        Ok((rows, total.counts().to_vec()))
    }

    /// Copy the keys of the chunks to their bins in `output`, with the contract of [`scatter`].
    fn scatter<K: SortKey>(
        &self,
        chunks: &[&[K]],
        offsets: &WorkerOffsets,
        bin_of: impl Fn(K) -> Result<usize, ContractViolation> + Sync,
        output: &mut [K],
    ) -> Result<(), ContractViolation> {
        scatter(chunks, offsets, bin_of, output)
    }
}

/// Every step of a node on the calling thread.
#[derive(Debug, Clone, Copy)]
pub struct Sequential;

impl NodeSteps for Sequential {}

/// Check the root of a block and allocate its scratch array.
///
/// The result is a [`LeafReason`] when the block must be one leaf: for the reasons of [`check_node`],
/// when there is no `plan`, or when the plan does not fit in the budget.
pub fn open_block<K: SortKey>(
    keys: &[K],
    bounds: &Bounds<K>,
    settings: &BlockSettings,
    plan: impl FnOnce() -> Option<MemoryPlan<K>>,
) -> Result<Vec<K>, LeafReason> {
    if let Some(reason) = check_node(bounds, keys.len(), 0, &settings.config) {
        return Err(reason);
    }
    let plan = plan().ok_or(LeafReason::MemoryBudget)?;
    reserve_scratch(&plan, settings.budget, keys[0])
}

/// [`LeafReason::Standard`] when the block has more than one key and at most `standard_max_keys` keys,
/// and `None` otherwise, so a block of at most one key keeps [`LeafReason::AtMostOneKey`]. It reads only
/// the length of the block and comes before [`presorted_leaf`] and the bounds.
pub fn standard_leaf<K>(keys: &[K], settings: &BlockSettings) -> Option<LeafReason> {
    (keys.len() > 1 && keys.len() <= settings.standard_max_keys).then_some(LeafReason::Standard)
}

/// The leaf of an ordered block, found before its bounds, or `None` when the block must be opened.
///
/// Only with `detect_presorted`, and only for a block above `small_node_keys` at a depth limit above 0,
/// so that the reasons of [`check_node`] for at most one key, a small node and the depth limit are
/// unchanged. An ascending block whose first and last keys are equal is [`LeafReason::Constant`], as
/// [`check_node`] would find. Otherwise the reason is the one of [`presorted`]. The check reads the keys
/// once and stops at the first pair that rules out both directions, without the pass of the bounds.
pub fn presorted_leaf<K: SortKey>(keys: &[K], settings: &BlockSettings) -> Option<LeafReason> {
    presorted_leaf_by(keys, settings, key_order)
}

/// [`presorted_leaf`] with `order`, which must give the result of [`key_order`] for the whole block, for
/// instance from its parts on several workers.
pub fn presorted_leaf_by<K: SortKey>(
    keys: &[K],
    settings: &BlockSettings,
    order: impl FnOnce(&[K]) -> (bool, bool),
) -> Option<LeafReason> {
    let config = &settings.config;
    if !settings.detect_presorted
        || keys.len() <= config.small_node_keys()
        || config.max_depth() == 0
    {
        return None;
    }
    let (ascending, descending) = order(keys);
    match order_reason(ascending, descending)? {
        LeafReason::Sorted if keys[0].total_order(&keys[keys.len() - 1]).is_eq() => {
            Some(LeafReason::Constant)
        }
        reason => Some(reason),
    }
}

/// Sort a block that is one leaf, without scratch. A [`LeafReason::Reversed`] block is reversed.
pub fn sort_single_leaf<K: SortKey>(keys: &mut [K], reason: LeafReason) -> BlockLeaf {
    if reason == LeafReason::Reversed {
        keys.reverse();
    } else if reason.needs_sort() {
        reference_sort(keys);
    }
    BlockLeaf {
        range: 0..keys.len(),
        depth: 0,
        reason,
    }
}

/// A node of a block, with exclusive access to its positions in both arrays (METHOD.md, Section 8).
///
/// Two nodes of the same depth never share a position, so they can be processed on different threads.
#[derive(Debug)]
pub struct BlockNode<'a, K> {
    buffers: Buffers<'a, K>,
    /// First position of the node in the block.
    start: usize,
    depth: usize,
}

impl<'a, K: SortKey> BlockNode<'a, K> {
    /// The root of a block. Its keys are in the primary array.
    pub fn root(buffers: Buffers<'a, K>) -> Self {
        Self {
            buffers,
            start: 0,
            depth: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.buffers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffers.is_empty()
    }

    /// First position of the node in the block.
    pub fn start(&self) -> usize {
        self.start
    }

    /// Scatter the keys into the bins of the best split, or return why the node is a leaf.
    ///
    /// `bounds` must be the bounds of the keys when they are known. `block_target` is the target load of
    /// the whole block. After a split, the keys of the children are in the other array, and
    /// [`Self::for_each_child`] gives the children.
    pub fn split(
        &mut self,
        bounds: Option<Bounds<K>>,
        settings: &BlockSettings,
        block_target: &TargetLoad,
        steps: &impl NodeSteps,
    ) -> Result<Result<BinOffsets, LeafReason>, ContractViolation> {
        let range = 0..self.len();
        let (source, output) = self
            .buffers
            .scatter_pair(Buffer::at_depth(self.depth), range)
            .ok_or(ContractViolation::InvalidLeaves)?;
        let bounds = bounds.unwrap_or_else(|| steps.bounds(source));
        match check_node(&bounds, source.len(), self.depth, &settings.config) {
            Some(reason) => Ok(Err(reason)),
            None => scatter_best_split(source, output, &bounds, settings, block_target, steps),
        }
    }

    /// The positions of the node, seen as a group of children. Use it after a split.
    pub fn into_children(self) -> Self {
        Self {
            depth: self.depth + 1,
            ..self
        }
    }

    /// Cut a group of nodes after its first `keys` keys. `None` when it has fewer keys.
    pub fn split_at(self, keys: usize) -> Option<(Self, Self)> {
        let (first, second) = self.buffers.split_at(keys)?;
        let node = |buffers, start| Self {
            buffers,
            start,
            depth: self.depth,
        };
        Some((node(first, self.start), node(second, self.start + keys)))
    }

    /// Call `visit` with each nonempty node of a group, in position order.
    ///
    /// The nodes are between consecutive `positions`, such as [`BinOffsets::positions`]. They must
    /// increase and cover the group exactly. Otherwise the result is
    /// [`ContractViolation::InvalidLeaves`].
    pub fn for_each_child(
        self,
        positions: &[usize],
        mut visit: impl FnMut(Self) -> Result<(), ContractViolation>,
    ) -> Result<(), ContractViolation> {
        let mut rest = self;
        for pair in positions.windows(2) {
            let keys = pair[1]
                .checked_sub(pair[0])
                .ok_or(ContractViolation::InvalidLeaves)?;
            let (child, others) = rest
                .split_at(keys)
                .ok_or(ContractViolation::InvalidLeaves)?;
            rest = others;
            if !child.is_empty() {
                visit(child)?;
            }
        }
        if rest.is_empty() {
            Ok(())
        } else {
            Err(ContractViolation::InvalidLeaves)
        }
    }

    /// Sort the node as a leaf if needed and put its keys in the primary array.
    pub fn finish(
        mut self,
        reason: LeafReason,
        stats: &mut BlockStats,
        on_leaf: &mut dyn FnMut(BlockLeaf),
    ) -> Result<(), ContractViolation> {
        let buffer = Buffer::at_depth(self.depth);
        let keys = self
            .buffers
            .keys_mut(buffer, 0..self.buffers.len())
            .ok_or(ContractViolation::InvalidLeaves)?;
        if reason.needs_sort() {
            reference_sort(keys);
        }
        stats.copied_keys += self
            .buffers
            .publish(buffer, 0..self.buffers.len())
            .ok_or(ContractViolation::InvalidLeaves)?;
        on_leaf(BlockLeaf {
            range: self.start..self.start + self.buffers.len(),
            depth: self.depth,
            reason,
        });
        Ok(())
    }

    /// Process the node and its descendants on the calling thread. `on_leaf` receives the leaves in
    /// position order.
    pub fn sort(
        mut self,
        bounds: Option<Bounds<K>>,
        settings: &BlockSettings,
        block_target: &TargetLoad,
        stats: &mut BlockStats,
        on_leaf: &mut dyn FnMut(BlockLeaf),
    ) -> Result<(), ContractViolation> {
        match self.split(bounds, settings, block_target, &Sequential)? {
            Err(reason) => self.finish(reason, stats, on_leaf),
            Ok(bins) => {
                stats.splits += 1;
                self.into_children()
                    .for_each_child(bins.positions(), |child| {
                        child.sort(None, settings, block_target, stats, on_leaf)
                    })
            }
        }
    }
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
    let mut stats = BlockStats::default();
    if let Some(reason) = standard_leaf(keys, settings).or_else(|| presorted_leaf(keys, settings)) {
        on_leaf(sort_single_leaf(keys, reason));
        return Ok(stats);
    }
    let bounds = Bounds::of(keys);
    let mut scratch = match open_block(keys, &bounds, settings, || settings.memory_plan(keys.len()))
    {
        Ok(scratch) => scratch,
        Err(reason) => {
            on_leaf(sort_single_leaf(keys, reason));
            return Ok(stats);
        }
    };
    let target = settings.target(keys.len());
    BlockNode::root(Buffers::new(keys, &mut scratch)?).sort(
        Some(bounds),
        settings,
        &target,
        &mut stats,
        &mut on_leaf,
    )?;
    Ok(stats)
}

/// Choose a split of the node and scatter its keys from `source` to `output`, or return why the node is
/// a leaf. Only the offsets of the bins are kept for the children.
fn scatter_best_split<K: SortKey>(
    source: &[K],
    output: &mut [K],
    bounds: &Bounds<K>,
    settings: &BlockSettings,
    block_target: &TargetLoad,
    steps: &impl NodeSteps,
) -> Result<Result<BinOffsets, LeafReason>, ContractViolation> {
    let config = &settings.config;
    let union = BlockGrid::union(bounds, config);
    let (rows, total) = steps.count(&union, source, config)?;
    let counts = &total[..];
    let mut partitions = vec![
        Partition::cells(counts),
        Partition::nested(counts, &union, &BlockGrid::linear(bounds, config))?,
        Partition::nested(counts, &union, &BlockGrid::geometric(bounds, config))?,
        Partition::coalesce(counts, &settings.target(source.len()))?,
    ];
    let grid_partitions = partitions.len();
    let union_cells = union.cell_count();
    // Each grid with its exact counts in each chunk.
    let mut profiles = vec![(union, rows)];
    if settings.sampled_splitters {
        let sample = sample_keys(source, union_cells.saturating_mul(SAMPLE_KEYS_PER_CELL));
        let grid = BlockGrid::from_candidates(bounds, &quantile_candidates(&sample, union_cells));
        let (rows, total) = steps.count(&grid, source, config)?;
        partitions.push(Partition::cells(&total));
        profiles.push((grid, rows));
    }
    // The workers that will really process this node.
    let model = settings.model.for_node(source.len() as u64, block_target);
    let mut choice = choose_split(&model, &partitions);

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
                let (rows, total) = steps.count(&grid, source, config)?;
                partitions.push(Partition::cells(&total));
                profiles.push((grid, rows));
            }
            choice = choose_split(&model, &partitions);
        }
    }
    let index = match choice {
        Ok((index, _)) => index,
        Err(reason) => return Ok(Err(reason)),
    };
    // The first partitions all group the cells of the union grid. The sample grid and each fallback grid
    // have their own, in that order. The
    // candidates that are not chosen are released before the offsets are allocated.
    let (grid, rows) = profiles.swap_remove((index + 1).saturating_sub(grid_partitions));
    let partition = partitions.swap_remove(index);
    drop((profiles, partitions, total));

    let rows = rows
        .iter()
        .map(|row| partition.group(row.counts()))
        .collect::<Result<Vec<_>, _>>()?;
    let chunks: Vec<&[K]> = source.chunks(config.chunk_keys()).collect();
    let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
    let offsets = WorkerOffsets::new(partition.bin_count(), &rows, &lengths)?;
    let bin_of = |key: K| partition.bin_of_cell(grid.cell_of(key)?);
    steps.scatter(&chunks, &offsets, bin_of, output)?;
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
            detect_presorted: false,
            standard_max_keys: 0,
            sampled_splitters: false,
        }
    }

    #[test]
    fn children_that_do_not_cover_their_parent_are_an_error() {
        let visit = |positions: &[usize]| {
            let (mut keys, mut scratch) = ([4_u32, 3, 2, 1], [0; 4]);
            let buffers = Buffers::new(&mut keys, &mut scratch).unwrap();
            let mut starts = Vec::new();
            let node = BlockNode::root(buffers).into_children();
            let result = node.for_each_child(positions, |child| {
                starts.push(child.start()..child.start() + child.len());
                Ok(())
            });
            result.map(|()| starts)
        };
        // Only the differences matter, so a group can use a part of the positions of its parent.
        assert_eq!(visit(&[0, 1, 1, 4]), Ok(vec![0..1, 1..4]));
        assert_eq!(visit(&[7, 9, 11]), Ok(vec![0..2, 2..4]));
        for positions in [&[][..], &[0], &[0, 3], &[0, 5], &[0, 3, 2, 4]] {
            assert_eq!(visit(positions), Err(ContractViolation::InvalidLeaves));
        }
    }

    #[test]
    fn cells_are_coalesced_for_the_target_of_the_node() {
        let settings = settings();
        let keys: Vec<u32> = (0..1_000).map(|index| index * 7_919 % 1_009).collect();
        let mut output = keys.clone();
        // This node is large in its block of 1,500 keys, whose limit of 825 keys would make larger bins
        // than the limit of 550 keys of the node.
        let block_target = settings.target(1_500);
        let bounds = Bounds::of(&keys);
        let bins = scatter_best_split(
            &keys,
            &mut output,
            &bounds,
            &settings,
            &block_target,
            &Sequential,
        );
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

    #[test]
    fn a_small_node_is_scored_with_one_worker() {
        let settings = settings();
        let keys: Vec<u32> = (0..1_000).map(|index| index * 7_919 % 1_009).collect();
        let mut output = keys.clone();
        let bounds = Bounds::of(&keys);
        // In a block of 1,000,000 keys, this node is one task. With two workers in its score, an even
        // split would pay. With one, it does not.
        let block_target = settings.target(1_000_000);
        let split = |block_target, output: &mut [u32]| {
            scatter_best_split(&keys, output, &bounds, &settings, block_target, &Sequential)
        };
        assert_eq!(
            split(&block_target, &mut output),
            Ok(Err(LeafReason::NotProfitable))
        );
        let large = settings.target(1_000);
        assert!(split(&large, &mut output).unwrap().is_ok());
    }
}
