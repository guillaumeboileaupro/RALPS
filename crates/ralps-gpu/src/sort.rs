//! Sort of a block on the GPU, chaining the passes of P09.3 to P09.5 (P09.6).
//!
//! The processor drives the recursion and the GPU does every pass over the keys. A node longer than a leaf gets its
//! bounds, then the counts of its union grid. When one cell holds every key, the union grid cannot split the node, and
//! the cells of the leading radix digit of the range from the smallest key to the encoding below the largest take its
//! place. A grid keeps only the boundaries strictly between the bounds of a node, so these cells, unlike those of the
//! full range, always put the smallest and the largest key in different cells, and the recursion ends. Only a node of
//! two adjacent encodings has no such boundary: the processor counts its smallest keys and fills it. The keys are
//! scattered into one bin per cell, the bins longer than a leaf are split again, and all the leaves are sorted
//! together at the end. A node whose keys are all equal is already sorted.
//!
//! With [`DeviceSortOptions::global_leaf_keys`], a node above the leaf capacity and of at most that many keys is not
//! split: it is a global leaf, sorted in global memory in the same submission as the other leaves (P13.4).

use std::ops::Range;

use ralps_core::{radix_candidates, BlockGrid, Bounds, Partition, SortConfig, SortKey};

use crate::global::GlobalPlan;
use crate::leaves::LeafPlan;
use crate::run::{run, storage, u64_bytes, words_u64};
use crate::{
    check_leaves, device_bounds, device_histogram, device_scatter, device_sort_leaves, grid_shape,
    leaf_capacity, GpuDevice, GpuError, SCATTER_TILE,
};

/// Bits of the radix digit used when the union grid cannot split a node: at most 256 cells.
pub const FALLBACK_DIGIT_BITS: u32 = 8;

/// What the GPU sort did, for the evidence of a run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeviceSortStats {
    /// Nodes split by a scatter.
    pub nodes: usize,
    /// Nodes split by the radix digit because the union grid could not split them.
    pub radix_nodes: usize,
    /// Nodes whose keys were all equal.
    pub equal_nodes: usize,
    /// Nodes of two adjacent encodings, filled by the processor.
    pub adjacent_nodes: usize,
    /// Leaves of two keys or more sorted in shared memory.
    pub leaves: usize,
    /// Leaves above the leaf capacity sorted in global memory.
    pub global_leaves: usize,
    /// Deepest node, the block being at depth 0.
    pub max_depth: usize,
}

/// How [`device_sort_with`] treats the nodes above the leaf capacity.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeviceSortOptions {
    /// A node above the leaf capacity and of at most this many keys is sorted in global memory instead of being
    /// split. At or below the leaf capacity, including the default 0, every such node is split as before.
    pub global_leaf_keys: usize,
}

/// A grid of a node and the number of its keys in each cell.
type Split<K> = (BlockGrid<K>, Vec<u64>);

/// The grid of a node of distinct keys and its counts: the union grid, or the radix cells when the union grid has one
/// cell with every key. `None` for a node of two adjacent encodings, which no grid splits.
fn split_grid<K: SortKey>(
    gpu: &GpuDevice,
    keys: &[K],
    bounds: &Bounds<K>,
    config: &SortConfig,
    stats: &mut DeviceSortStats,
) -> Result<Option<Split<K>>, GpuError> {
    let grid = BlockGrid::union(bounds, config);
    let counts = device_histogram(gpu, &grid, keys)?;
    if counts.iter().all(|&count| count < keys.len() as u64) {
        return Ok(Some((grid, counts)));
    }
    // One cell holds every key, so the keys are in one region and the grid of that region spans `low..=high`.
    let (low, high) = ordered_range(bounds);
    if high - low == 1 {
        return Ok(None);
    }
    stats.radix_nodes += 1;
    // The candidates of `low..=high - 1` are above `low` and below `high`, and there is at least one.
    let below = Bounds::of(&[K::from_ordered(low), K::from_ordered(high - 1)]);
    let candidates = radix_candidates(&below, FALLBACK_DIGIT_BITS);
    let grid = BlockGrid::from_candidates(bounds, &candidates);
    let counts = device_histogram(gpu, &grid, keys)?;
    if counts.iter().any(|&count| count >= keys.len() as u64) {
        // A boundary strictly between the bounds separates the smallest and the largest key, so this does not
        // happen; it would otherwise loop forever.
        return Err(GpuError::Check(
            "the radix cells did not split a node of distinct keys".to_string(),
        ));
    }
    Ok(Some((grid, counts)))
}

/// The ordered encodings of the smallest and the largest key of a block that has keys.
fn ordered_range<K: SortKey>(bounds: &Bounds<K>) -> (u64, u64) {
    bounds.overall().map_or((0, 0), |range| {
        (range.min().to_ordered(), range.max().to_ordered())
    })
}

/// Sort `keys` in the order of `SortKey::total_order` on the GPU, with the grids of `config`.
///
/// The result equals `ralps_core::reference_sort` bit for bit. After an error, such as [`GpuError::TooLarge`] for
/// keys that do not fit in one buffer of the device, `keys` is unchanged.
pub fn device_sort<K: SortKey>(
    gpu: &GpuDevice,
    keys: &mut [K],
    config: &SortConfig,
) -> Result<DeviceSortStats, GpuError> {
    device_sort_with(gpu, keys, config, &DeviceSortOptions::default())
}

/// [`device_sort`] with `options`. The result is the same; only the passes differ.
pub fn device_sort_with<K: SortKey>(
    gpu: &GpuDevice,
    keys: &mut [K],
    config: &SortConfig,
    options: &DeviceSortOptions,
) -> Result<DeviceSortStats, GpuError> {
    let capacity = leaf_capacity(&gpu.summary).max(1);
    let mut stats = DeviceSortStats::default();
    // Refuse keys beyond one buffer of the device before copying them.
    grid_shape(keys.len(), SCATTER_TILE, &gpu.summary)?;
    let mut work = keys.to_vec();
    let mut leaves: Vec<Range<usize>> = Vec::new();
    let mut global: Vec<Range<usize>> = Vec::new();
    let mut nodes = vec![(0..work.len(), 0_usize)];
    while let Some((node, depth)) = nodes.pop() {
        stats.max_depth = stats.max_depth.max(depth);
        if node.len() <= capacity {
            if node.len() > 1 {
                leaves.push(node);
            }
            continue;
        }
        if node.len() <= options.global_leaf_keys {
            global.push(node);
            continue;
        }
        let slice = &mut work[node.clone()];
        let bounds = device_bounds(gpu, slice)?;
        let (low, high) = ordered_range(&bounds);
        if low == high {
            stats.equal_nodes += 1;
            continue;
        }
        let Some((grid, counts)) = split_grid(gpu, slice, &bounds, config, &mut stats)? else {
            // Two adjacent encodings: the smallest keys first, then the largest.
            let smallest = slice.iter().filter(|key| key.to_ordered() == low).count();
            let (first, rest) = slice.split_at_mut(smallest);
            first.fill(K::from_ordered(low));
            rest.fill(K::from_ordered(high));
            stats.adjacent_nodes += 1;
            continue;
        };
        let partition = Partition::cells(&counts);
        let scattered = device_scatter(gpu, &grid, &partition, slice)?;
        slice.copy_from_slice(&scattered);
        stats.nodes += 1;
        let mut start = node.start;
        for &count in &counts {
            // The counts sum to the length of the node, so they fit in usize.
            let end = start + count as usize;
            nodes.push((start..end, depth + 1));
            start = end;
        }
    }
    leaves.sort_unstable_by_key(|leaf| leaf.start);
    stats.leaves = leaves.len();
    if global.is_empty() {
        device_sort_leaves(gpu, &mut work, &leaves)?;
    } else {
        global.sort_unstable_by_key(|leaf| leaf.start);
        stats.global_leaves = global.len();
        sort_all_leaves(gpu, &mut work, &leaves, &global)?;
    }
    keys.copy_from_slice(&work);
    Ok(stats)
}

/// Sort the leaves of shared memory and the global leaves of `keys` in one submission. Both lists are in ascending
/// order, and no leaf overlaps another.
fn sort_all_leaves<K: SortKey>(
    gpu: &GpuDevice,
    keys: &mut [K],
    leaves: &[Range<usize>],
    global: &[Range<usize>],
) -> Result<(), GpuError> {
    check_leaves(keys.len(), leaves, leaf_capacity(&gpu.summary))?;
    check_leaves(keys.len(), global, usize::MAX)?;
    let shared = LeafPlan::new(gpu, keys.len(), leaves)?;
    let Some(global) = GlobalPlan::new(gpu, keys.len(), global)? else {
        return device_sort_leaves(gpu, keys, leaves);
    };
    let ordered: Vec<u64> = keys.iter().map(|key| key.to_ordered()).collect();
    let key_buffer = storage(gpu, "keys", &u64_bytes(&ordered));
    let outputs = run(gpu, |encoder| {
        if let Some(shared) = &shared {
            shared.record(gpu, encoder, &key_buffer);
        }
        global.record(gpu, encoder, &key_buffer);
        vec![key_buffer.clone()]
    })?;
    for (key, encoding) in keys.iter_mut().zip(words_u64(&outputs[0])) {
        *key = K::from_ordered(encoding);
    }
    Ok(())
}
