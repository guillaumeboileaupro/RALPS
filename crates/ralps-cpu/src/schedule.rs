use std::mem::size_of;
use std::num::NonZeroUsize;
use std::ops::Range;
use std::sync::{Mutex, PoisonError};

use ralps_core::{
    key_order, open_block, presorted_leaf_by, sort_single_leaf, standard_leaf, BlockGrid,
    BlockLeaf, BlockNode, BlockSettings, BlockStats, Bounds, Buffers, ContractViolation, Histogram,
    LeafReason, MemoryPlan, NodeSteps, SortConfig, SortKey, TargetLoad, WorkerOffsets,
};
use rayon::prelude::*;
use rayon::Scope;

use crate::{count_chunks, reduce_counts, scatter_chunks, CpuPool};

/// Sort a block on the workers of `pool` (METHOD.md, Section 12, R07, R10, R14).
///
/// The output, the set of leaves and the totals are those of [`ralps_core::sort_block`] with the same
/// settings, for every number of workers. The target load uses `settings.model.workers`, which can differ
/// from the workers of the pool.
///
/// A node above the overload limit of the block is large. Large nodes are split one after the other,
/// and their bounds, counts and scatter use all the workers. The other nodes are grouped in
/// independent tasks of at most this limit, and each task runs on one worker. A block that is not
/// large is one task.
///
/// `on_leaf` receives every leaf once, when its keys are at their final positions. It is called on the
/// workers, possibly at the same time and in any order. It must not call Rayon, because a worker that
/// waits in it could start another task, which [`block_plan`] does not count. A panic of `on_leaf`
/// continues in the caller after the other tasks, and the pool can still be used.
///
/// When [`block_plan`] does not fit in the budget, the block is one [`LeafReason::MemoryBudget`] leaf. A
/// [`ContractViolation`] is a defect in RALPS. The error of the first node in position order is returned
/// after every task has finished, and the contents of `keys` are then not specified.
pub fn sort_block<K: SortKey>(
    pool: &CpuPool,
    keys: &mut [K],
    settings: &BlockSettings,
    on_leaf: impl Fn(BlockLeaf) + Sync,
) -> Result<BlockStats, ContractViolation> {
    let on_leaf = &on_leaf;
    if let Some(reason) = standard_leaf(keys, settings) {
        on_leaf(sort_single_leaf(keys, reason));
        return Ok(BlockStats::default());
    }
    pool.run(|| {
        let chunk_keys = settings.config.chunk_keys();
        if let Some(reason) =
            presorted_leaf_by(keys, settings, |keys| key_order_chunks(keys, chunk_keys))
        {
            on_leaf(sort_single_leaf(keys, reason));
            return Ok(BlockStats::default());
        }
        let steps = PoolSteps {
            pool,
            chunk_keys: settings.config.chunk_keys(),
        };
        let bounds = steps.bounds(keys);
        let plan = || block_plan(pool.workers(), settings, keys.len());
        let mut scratch = match open_block(keys, &bounds, settings, plan) {
            Ok(scratch) => scratch,
            Err(reason) => {
                on_leaf(sort_single_leaf(keys, reason));
                return Ok(BlockStats::default());
            }
        };
        let target = settings.target(keys.len());
        let schedule = Schedule {
            steps,
            settings,
            target,
            limit: task_limit(&target),
            on_leaf,
            totals: Mutex::default(),
        };
        let root = BlockNode::root(Buffers::new(keys, &mut scratch)?);
        rayon::scope(|scope| schedule.run(scope, root, bounds));
        let totals = schedule.totals.into_inner();
        let totals = totals.unwrap_or_else(PoisonError::into_inner);
        totals.into_result()
    })
}

/// [`key_order`] of `keys`, from chunks of at most `chunk_keys` keys on the workers of the current pool.
/// Each chunk is read with the first key of the next one, so every adjacent pair is compared once.
pub fn key_order_chunks<K: SortKey>(keys: &[K], chunk_keys: usize) -> (bool, bool) {
    let chunk_keys = chunk_keys.max(1);
    if keys.len() <= chunk_keys {
        return key_order(keys);
    }
    (0..keys.len().div_ceil(chunk_keys))
        .into_par_iter()
        .map(|chunk| {
            let start = chunk * chunk_keys;
            key_order(&keys[start..keys.len().min(start + chunk_keys + 1)])
        })
        .reduce(|| (true, true), |(a, d), (b, e)| (a && b, d && e))
}

/// Memory plan of [`sort_block`] for a block of `keys` keys on `workers` workers. `None` when a size does
/// not fit in `usize`.
///
/// Let L be the overload limit, D the depth bound and c the largest number of cells. A block of at most
/// L keys has the plan of the sequential recursion. Otherwise there are at most q = keys / (L + 1) large
/// nodes at each depth, and the plan adds to the sequential one:
///
/// - the metadata of one depth-first path of a node of L keys for each worker;
/// - one output slice per chunk and cell for the parallel scatter of one large node, instead of the
///   cursors of one chunk;
/// - the positions of the children of every large node: at most D q c;
/// - at most 3 q (D + 1) waiting tasks or large nodes, with one more position each.
///
/// The records that Rayon adds to a task are not counted.
pub fn block_plan<K: SortKey>(
    workers: NonZeroUsize,
    settings: &BlockSettings,
    keys: usize,
) -> Option<MemoryPlan<K>> {
    let plan = settings.memory_plan::<K>(keys)?;
    let limit = task_limit(&settings.target(keys));
    if keys <= limit {
        return Some(plan);
    }
    let paths = settings
        .memory_plan::<K>(limit)?
        .metadata_bytes()
        .checked_mul(workers.get())?;
    // Only one large node is scattered at a time, and the root has the most chunks.
    let chunks = keys.div_ceil(settings.config.chunk_keys());
    let slices = (chunks - 1)
        .checked_mul(settings.max_cells()?)?
        .checked_mul(size_of::<&mut [K]>())?;
    // The limit is smaller than `keys` here, and the depth bound is at most 64.
    let large = keys / (limit + 1);
    let positions = large
        .checked_mul(plan.depth_bound())?
        .checked_mul(settings.max_cells()?)?
        .checked_mul(size_of::<usize>())?;
    let records = large
        .checked_mul(3 * (plan.depth_bound() + 1))?
        .checked_mul(size_of::<Task<'_, K>>() + size_of::<usize>())?;
    let more = paths
        .checked_add(slices)?
        .checked_add(positions)?
        .checked_add(records)?;
    plan.with_more_metadata(more)
}

/// Largest number of keys of a task that has several nodes.
fn task_limit(target: &TargetLoad) -> usize {
    usize::try_from(target.limit()).unwrap_or(usize::MAX)
}

/// Group consecutive bins into ranges of at most `limit` keys. A larger bin is alone in its range. Every
/// range has keys, and each nonempty bin is in one range.
///
/// Two adjacent ranges of small bins have more than `limit` keys together, so few keys cannot give many
/// tasks.
fn group_bins(positions: &[usize], limit: usize) -> Vec<Range<usize>> {
    let keys = |bins: &Range<usize>| positions[bins.end] - positions[bins.start];
    let mut groups: Vec<Range<usize>> = Vec::new();
    for bin in 0..positions.len().saturating_sub(1) {
        if keys(&(bin..bin + 1)) == 0 {
            continue;
        }
        match groups.last_mut() {
            Some(group) if keys(&(group.start..bin + 1)) <= limit => group.end = bin + 1,
            _ => groups.push(bin..bin + 1),
        }
    }
    groups
}

/// The passes over a node on the workers of a pool.
struct PoolSteps<'a> {
    pool: &'a CpuPool,
    chunk_keys: usize,
}

impl NodeSteps for PoolSteps<'_> {
    fn bounds<K: SortKey>(&self, keys: &[K]) -> Bounds<K> {
        self.pool.run(|| {
            keys.par_chunks(self.chunk_keys)
                .map(Bounds::of)
                .reduce(|| Bounds::EMPTY, Bounds::merge)
        })
    }

    fn count<K: SortKey>(
        &self,
        grid: &BlockGrid<K>,
        keys: &[K],
        config: &SortConfig,
    ) -> Result<(Vec<Histogram>, Vec<u64>), ContractViolation> {
        let rows = count_chunks(self.pool, grid, keys, config)?;
        let counts: Vec<&[u64]> = rows.iter().map(Histogram::counts).collect();
        let total = reduce_counts(self.pool, grid.cell_count(), &counts)?;
        Ok((rows, total))
    }

    fn scatter<K: SortKey>(
        &self,
        chunks: &[&[K]],
        offsets: &WorkerOffsets,
        bin_of: impl Fn(K) -> Result<usize, ContractViolation> + Sync,
        output: &mut [K],
    ) -> Result<(), ContractViolation> {
        scatter_chunks(self.pool, chunks, offsets, bin_of, output)
    }
}

/// Work of one worker, which never waits for another task.
enum Task<'a, K> {
    /// Process the nodes between consecutive positions, with their descendants.
    Nodes(BlockNode<'a, K>, Vec<usize>),
    /// Finish a large leaf.
    Leaf(BlockNode<'a, K>, LeafReason),
}

#[derive(Default)]
struct Totals {
    stats: BlockStats,
    /// First error in position order, with the start of its node.
    error: Option<(usize, ContractViolation)>,
}

impl Totals {
    fn into_result(self) -> Result<BlockStats, ContractViolation> {
        match self.error {
            Some((_, error)) => Err(error),
            None => Ok(self.stats),
        }
    }
}

/// Everything that the tasks of one block share.
struct Schedule<'a, F> {
    steps: PoolSteps<'a>,
    settings: &'a BlockSettings,
    target: TargetLoad,
    limit: usize,
    on_leaf: F,
    totals: Mutex<Totals>,
}

impl<F: Fn(BlockLeaf) + Sync> Schedule<'_, F> {
    /// Split the large nodes on the calling worker and start the tasks.
    fn run<'s, K: SortKey>(&'s self, scope: &Scope<'s>, root: BlockNode<'s, K>, bounds: Bounds<K>) {
        if root.len() <= self.limit {
            let mut stats = BlockStats::default();
            let mut on_leaf = |leaf| (self.on_leaf)(leaf);
            let result = root.sort(
                Some(bounds),
                self.settings,
                &self.target,
                &mut stats,
                &mut on_leaf,
            );
            return self.add(0, stats, result);
        }
        // Only large nodes wait here. They are disjoint, so there are few of them.
        let mut large = vec![root];
        let mut bounds = Some(bounds);
        while let Some(node) = large.pop() {
            let start = node.start();
            if let Err(error) = self.split(scope, node, bounds.take(), &mut large) {
                self.add(start, BlockStats::default(), Err(error));
            }
        }
    }

    /// Split one large node. Its large children are added to `large`, and the others become tasks.
    fn split<'s, K: SortKey>(
        &'s self,
        scope: &Scope<'s>,
        mut node: BlockNode<'s, K>,
        bounds: Option<Bounds<K>>,
        large: &mut Vec<BlockNode<'s, K>>,
    ) -> Result<(), ContractViolation> {
        let start = node.start();
        let bins = match node.split(bounds, self.settings, &self.target, &self.steps)? {
            Ok(bins) => bins,
            Err(reason) => {
                scope.spawn(move |_| self.execute(Task::Leaf(node, reason)));
                return Ok(());
            }
        };
        let split = BlockStats {
            splits: 1,
            copied_keys: 0,
        };
        self.add(start, split, Ok(()));
        let positions = bins.positions();
        let mut rest = node.into_children();
        for group in group_bins(positions, self.limit) {
            let keys = positions[group.end] - positions[group.start];
            let (nodes, others) = rest
                .split_at(keys)
                .ok_or(ContractViolation::InvalidLeaves)?;
            rest = others;
            if keys > self.limit {
                large.push(nodes);
            } else {
                let positions = positions[group.start..=group.end].to_vec();
                scope.spawn(move |_| self.execute(Task::Nodes(nodes, positions)));
            }
        }
        if rest.is_empty() {
            Ok(())
        } else {
            Err(ContractViolation::InvalidLeaves)
        }
    }

    /// Run one task on the calling worker.
    fn execute<K: SortKey>(&self, task: Task<'_, K>) {
        let mut stats = BlockStats::default();
        let mut on_leaf = |leaf| (self.on_leaf)(leaf);
        let (start, result) = match task {
            Task::Leaf(node, reason) => {
                (node.start(), node.finish(reason, &mut stats, &mut on_leaf))
            }
            Task::Nodes(nodes, positions) => {
                let start = nodes.start();
                let result = nodes.for_each_child(&positions, |node| {
                    node.sort(None, self.settings, &self.target, &mut stats, &mut on_leaf)
                });
                (start, result)
            }
        };
        self.add(start, stats, result);
    }

    fn add(&self, start: usize, stats: BlockStats, result: Result<(), ContractViolation>) {
        let mut totals = self.totals.lock().unwrap_or_else(PoisonError::into_inner);
        totals.stats.splits += stats.splits;
        totals.stats.copied_keys += stats.copied_keys;
        if let Err(error) = result {
            if totals.error.is_none_or(|(first, _)| start < first) {
                totals.error = Some((start, error));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ralps_core::{CostModel, MemoryBudget, Sequential, SortParameters};

    use super::*;

    fn random_values(seed: u64, count: usize) -> Vec<u64> {
        let mut state = seed;
        (0..count)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                state ^ (state >> 29)
            })
            .collect()
    }

    #[test]
    fn groups_hold_every_key_once_and_are_few() {
        assert_eq!(group_bins(&[], 5), []);
        assert_eq!(group_bins(&[0], 5), []);
        assert_eq!(group_bins(&[0, 0, 0], 5), []);
        // Bins of 0, 2, 3, 0, 1, 6, 0, 5 and 0 keys.
        let positions = [0, 0, 2, 5, 5, 6, 12, 12, 17, 17];
        assert_eq!(group_bins(&positions, 5), [1..3, 4..5, 5..6, 7..8]);
        for seed in 0..2_000 {
            let values = random_values(seed, 41);
            let limit = 1 + (values[40] >> 8) as usize % 12;
            // Most bins are small and some are larger than the limit.
            let mut positions = vec![0];
            for value in &values[..40] {
                let size = (value >> 8) as usize % [3, 6, 30][(value >> 40) as usize % 3];
                positions.push(positions.last().unwrap() + size);
            }
            let groups = group_bins(&positions, limit);
            let mut end = 0;
            let mut large = 0;
            let mut floors = 0;
            for group in &groups {
                // Only empty bins are between two groups.
                assert_eq!(positions[group.start], end);
                end = positions[group.end];
                let keys = end - positions[group.start];
                assert!(keys > 0);
                if keys > limit {
                    assert_eq!(group.len(), 1);
                    large += 1;
                }
                floors += keys / (limit + 1);
            }
            assert_eq!(end, positions[40]);
            // The bound of METHOD.md, Section 12, for the small groups of one node.
            let keys = end / (limit + 1);
            assert!(floors <= keys && large <= keys);
            assert!(
                groups.len() - large <= 2 * keys + 1,
                "{positions:?} {limit}"
            );
        }
    }

    #[test]
    fn steps_on_the_pool_return_the_sequential_values() {
        let parameters = SortParameters {
            grid_intervals: 8,
            small_node_keys: 8,
            chunk_keys: 100,
            max_depth: 4,
        };
        let config = parameters.validate().unwrap();
        let pool = CpuPool::new(NonZeroUsize::new(3).unwrap()).unwrap();
        let steps = PoolSteps {
            pool: &pool,
            chunk_keys: 100,
        };
        // Any bits are a valid float, so every region can be present.
        let keys: Vec<f64> = random_values(1, 5_050)
            .into_iter()
            .map(f64::from_bits)
            .collect();
        for keys in [&keys[..], &keys[..1], &[]] {
            let bounds = steps.bounds(keys);
            // Equality of floats would reject the same NaN.
            let expected = format!("{:?}", Bounds::of(keys));
            assert_eq!(format!("{bounds:?}"), expected);
            let grid = BlockGrid::union(&bounds, &config);
            let counts = steps.count(&grid, keys, &config).unwrap();
            let (rows, total) = Sequential.count(&grid, keys, &config).unwrap();
            assert_eq!(counts.1, total);
            let rows_of = |rows: &[Histogram]| -> Vec<Vec<u64>> {
                rows.iter().map(|row| row.counts().to_vec()).collect()
            };
            assert_eq!(rows_of(&counts.0), rows_of(&rows));
        }
        let chunks: Vec<&[f64]> = keys.chunks(100).collect();
        let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
        let grid = BlockGrid::union(&Bounds::of(&keys), &config);
        let (rows, _) = Sequential.count(&grid, &keys, &config).unwrap();
        let offsets = WorkerOffsets::new(grid.cell_count(), &rows, &lengths).unwrap();
        // The test thread is not a worker, so the scatter must not run on it.
        let caller = std::thread::current().id();
        let on_workers = |key| {
            assert_ne!(std::thread::current().id(), caller);
            grid.cell_of(key)
        };
        let (mut output, mut expected) = (vec![0.0; 5_050], vec![0.0; 5_050]);
        let result = steps.scatter(&chunks, &offsets, on_workers, &mut output);
        result.unwrap();
        let cell_of = |key| grid.cell_of(key);
        let result = Sequential.scatter(&chunks, &offsets, cell_of, &mut expected);
        result.unwrap();
        let bits = |keys: &[f64]| -> Vec<u64> { keys.iter().map(|key| key.to_bits()).collect() };
        assert_eq!(bits(&output), bits(&expected));
    }

    #[test]
    fn the_first_error_in_position_order_is_kept() {
        let parameters = SortParameters::default();
        let settings = BlockSettings {
            config: parameters.validate().unwrap(),
            model: CostModel::default(),
            overdecomposition: NonZeroUsize::MIN,
            tolerance_percent: 0,
            fallback: None,
            budget: MemoryBudget::Unlimited,
            detect_presorted: false,
            standard_max_keys: 0,
            sampled_splitters: false,
        };
        let pool = CpuPool::new(NonZeroUsize::MIN).unwrap();
        let schedule = Schedule {
            steps: PoolSteps {
                pool: &pool,
                chunk_keys: 1,
            },
            settings: &settings,
            target: settings.target(10),
            limit: 10,
            on_leaf: |_| {},
            totals: Mutex::default(),
        };
        let stats = BlockStats {
            splits: 2,
            copied_keys: 3,
        };
        schedule.add(7, stats, Err(ContractViolation::CountMismatch));
        schedule.add(4, stats, Err(ContractViolation::InvalidLeaves));
        schedule.add(0, stats, Ok(()));
        schedule.add(5, stats, Err(ContractViolation::ArithmeticOverflow));
        {
            let totals = schedule.totals.lock().unwrap();
            assert_eq!(totals.error, Some((4, ContractViolation::InvalidLeaves)));
            assert_eq!((totals.stats.splits, totals.stats.copied_keys), (8, 12));
        }
        // A task whose positions do not cover its nodes reports the start of its nodes.
        let (mut keys, mut scratch) = ([3_u32, 2, 1], [0; 3]);
        let root = BlockNode::root(Buffers::new(&mut keys, &mut scratch).unwrap());
        let (_, nodes) = root.split_at(1).unwrap();
        schedule.execute(Task::Nodes(nodes, vec![0, 1]));
        let totals = schedule.totals.into_inner().unwrap();
        assert_eq!(totals.error, Some((1, ContractViolation::InvalidLeaves)));
        let result = totals.into_result();
        assert_eq!(result, Err(ContractViolation::InvalidLeaves));
    }

    #[test]
    fn large_children_wait_for_their_own_split() {
        let parameters = SortParameters {
            grid_intervals: 4,
            small_node_keys: 32,
            chunk_keys: 500,
            max_depth: 8,
        };
        let settings = BlockSettings {
            config: parameters.validate().unwrap(),
            model: CostModel {
                workers: NonZeroUsize::new(100).unwrap(),
                ..CostModel::default()
            },
            overdecomposition: NonZeroUsize::MIN,
            tolerance_percent: 10,
            fallback: None,
            budget: MemoryBudget::Unlimited,
            detect_presorted: false,
            standard_max_keys: 0,
            sampled_splitters: false,
        };
        let pool = CpuPool::new(NonZeroUsize::new(2).unwrap()).unwrap();
        let mut keys = random_values(3, 20_000);
        let mut scratch = keys.clone();
        let target = settings.target(keys.len());
        let finished = Mutex::new(Vec::new());
        let schedule = Schedule {
            steps: PoolSteps {
                pool: &pool,
                chunk_keys: 500,
            },
            settings: &settings,
            target,
            limit: task_limit(&target),
            on_leaf: |leaf: BlockLeaf| finished.lock().unwrap().push(leaf.range),
            totals: Mutex::default(),
        };
        let root = BlockNode::root(Buffers::new(&mut keys, &mut scratch).unwrap());
        let mut large = Vec::new();
        pool.run(|| {
            rayon::scope(|scope| schedule.split(scope, root, None, &mut large).unwrap());
        });
        // Every child is either waiting here or finished by a task, and no child is both.
        assert!(!large.is_empty());
        assert!(large.iter().all(|node| node.len() > schedule.limit));
        let waiting: usize = large.iter().map(BlockNode::len).sum();
        let sorted: usize = finished.lock().unwrap().iter().map(Range::len).sum();
        assert_eq!(waiting + sorted, 20_000);
    }
}
