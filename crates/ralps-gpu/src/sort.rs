//! Sort of a block on the GPU, chaining the passes of P09.3 to P09.5 (P09.6).
//!
//! The processor drives the recursion and the GPU does every pass over the keys. A node longer than a leaf gets its
//! bounds, then the counts of its union grid. When one cell holds every key, the union grid cannot split the node and
//! the cells of the leading radix digit take its place: the smallest and the largest key then fall in different
//! cells, so every child is shorter than its node and the recursion ends. The keys are scattered into one bin per
//! cell, the bins longer than a leaf are split again, and all the leaves are sorted together at the end. A node whose
//! keys are all equal is already sorted.

use std::ops::Range;

use ralps_core::{radix_candidates, BlockGrid, Bounds, Partition, SortConfig, SortKey};

use crate::{
    device_bounds, device_histogram, device_scatter, device_sort_leaves, grid_shape, leaf_capacity,
    GpuDevice, GpuError, SCATTER_TILE,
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
    /// Leaves of two keys or more sorted in shared memory.
    pub leaves: usize,
    /// Deepest node, the block being at depth 0.
    pub max_depth: usize,
}

/// The grid of a node and its counts: the union grid, or the radix cells when the union grid has one cell with every
/// key.
fn split_grid<K: SortKey>(
    gpu: &GpuDevice,
    keys: &[K],
    bounds: &Bounds<K>,
    config: &SortConfig,
    stats: &mut DeviceSortStats,
) -> Result<(BlockGrid<K>, Vec<u64>), GpuError> {
    let grid = BlockGrid::union(bounds, config);
    let counts = device_histogram(gpu, &grid, keys)?;
    if counts.iter().all(|&count| count < keys.len() as u64) {
        return Ok((grid, counts));
    }
    stats.radix_nodes += 1;
    let grid = BlockGrid::from_candidates(bounds, &radix_candidates(bounds, FALLBACK_DIGIT_BITS));
    let counts = device_histogram(gpu, &grid, keys)?;
    if counts.iter().any(|&count| count >= keys.len() as u64) {
        // Two distinct keys differ in their leading digit, so this does not happen; it would otherwise loop forever.
        return Err(GpuError::Check(
            "the radix cells did not split a node of distinct keys".to_string(),
        ));
    }
    Ok((grid, counts))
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
    let capacity = leaf_capacity(&gpu.summary).max(1);
    let mut stats = DeviceSortStats::default();
    // Refuse keys beyond one buffer of the device before copying them.
    grid_shape(keys.len(), SCATTER_TILE, &gpu.summary)?;
    let mut work = keys.to_vec();
    let mut leaves: Vec<Range<usize>> = Vec::new();
    let mut nodes = vec![(0..work.len(), 0_usize)];
    while let Some((node, depth)) = nodes.pop() {
        stats.max_depth = stats.max_depth.max(depth);
        if node.len() <= capacity {
            if node.len() > 1 {
                leaves.push(node);
            }
            continue;
        }
        let slice = &mut work[node.clone()];
        let bounds = device_bounds(gpu, slice)?;
        let distinct = bounds
            .overall()
            .is_some_and(|range| range.min().to_ordered() != range.max().to_ordered());
        if !distinct {
            stats.equal_nodes += 1;
            continue;
        }
        let (grid, counts) = split_grid(gpu, slice, &bounds, config, &mut stats)?;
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
    device_sort_leaves(gpu, &mut work, &leaves)?;
    keys.copy_from_slice(&work);
    Ok(stats)
}
