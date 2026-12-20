use std::mem::size_of;

use crate::{allocate_scratch, LeafReason, Region, SortConfig, SortKey};

/// Bytes of one counter, offset or position in the metadata model.
const COUNTER_BYTES: usize = size_of::<u64>();

/// Largest number of union cells in one node: 2B - 1 cells in each of the seven regions (Lemma 1).
/// `None` when the product does not fit in `usize`.
pub fn max_union_cells(config: &SortConfig) -> Option<usize> {
    config.max_region_cells().checked_mul(Region::ALL.len())
}

/// Logical bytes of the metadata of one profiled node of `K` keys, or `None` on overflow.
///
/// The model counts one boundary key per cell, one private counter per chunk and cell, one offset per
/// chunk and bin, and the bins + 1 positions of the bins. It counts contents, not allocator overhead.
pub fn node_metadata_bytes<K: SortKey>(cells: usize, bins: usize, chunks: usize) -> Option<usize> {
    let boundaries = cells.checked_mul(size_of::<K>())?;
    let counters = chunks
        .checked_mul(cells)?
        .checked_add(chunks.checked_mul(bins)?)?
        .checked_add(bins.checked_add(1)?)?;
    counters.checked_mul(COUNTER_BYTES)?.checked_add(boundaries)
}

/// Upper bounds on the depth and on the memory of the recursion of one block (METHOD.md, Section 8,
/// R08, R14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryPlan {
    keys: usize,
    depth_bound: usize,
    scratch_bytes: usize,
    metadata_bytes: usize,
    total_bytes: usize,
}

impl MemoryPlan {
    /// Plan a block of `keys` keys whose nodes have at most `max_cells` cells, for example
    /// [`max_union_cells`]. `None` when a size does not fit in `usize`.
    ///
    /// - The depth is at most `min(max_depth, keys - 1)` (Lemma 5).
    /// - The scratch is one array of `keys` keys, allocated once for the whole recursion.
    /// - A depth-first path holds the metadata of at most one node per depth. Every node has at most
    ///   `max_cells` cells and bins and at most as many chunks as the root, so the path holds at most
    ///   `depth_bound + 1` times the metadata of such a node.
    pub fn new<K: SortKey>(keys: usize, config: &SortConfig, max_cells: usize) -> Option<Self> {
        let depth_bound = config.max_depth().min(keys.saturating_sub(1));
        let scratch_bytes = keys.checked_mul(size_of::<K>())?;
        let chunks = keys.div_ceil(config.chunk_keys());
        let node = node_metadata_bytes::<K>(max_cells, max_cells, chunks)?;
        let metadata_bytes = node.checked_mul(depth_bound.checked_add(1)?)?;
        let total_bytes = scratch_bytes.checked_add(metadata_bytes)?;
        Some(Self {
            keys,
            depth_bound,
            scratch_bytes,
            metadata_bytes,
            total_bytes,
        })
    }

    /// Number of keys of the block.
    pub fn keys(&self) -> usize {
        self.keys
    }

    /// Largest depth of a node, so the recursion has at most `depth_bound + 1` levels.
    pub fn depth_bound(&self) -> usize {
        self.depth_bound
    }

    /// Bytes of the scratch array.
    pub fn scratch_bytes(&self) -> usize {
        self.scratch_bytes
    }

    /// Bytes of the metadata held at once on one depth-first path.
    pub fn metadata_bytes(&self) -> usize {
        self.metadata_bytes
    }

    /// Scratch and metadata bytes. The input itself is not counted.
    pub fn total_bytes(&self) -> usize {
        self.total_bytes
    }
}

/// Memory that the recursion of one block may use in addition to its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryBudget {
    Unlimited,
    Bytes(usize),
}

impl MemoryBudget {
    pub fn admits(self, bytes: usize) -> bool {
        match self {
            Self::Unlimited => true,
            Self::Bytes(limit) => bytes <= limit,
        }
    }
}

/// Allocate the scratch array of a plan, filled with `fill`.
///
/// The result is [`LeafReason::MemoryBudget`] when the plan exceeds the budget, or when the memory is
/// not available. The block is then one leaf, which the leaf sort handles without scratch. This is not
/// an error.
pub fn reserve_scratch<K: Copy>(
    plan: &MemoryPlan,
    budget: MemoryBudget,
    fill: K,
) -> Result<Vec<K>, LeafReason> {
    if !budget.admits(plan.total_bytes()) {
        return Err(LeafReason::MemoryBudget);
    }
    allocate_scratch(plan.keys(), fill).ok_or(LeafReason::MemoryBudget)
}
