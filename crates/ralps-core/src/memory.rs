use std::marker::PhantomData;
use std::mem::size_of;
use std::ops::Range;

use crate::{allocate_scratch, LeafReason, Region, SortConfig, SortKey, INDEX_ENTRIES_PER_CELL};

/// Bytes of one counter or position. A position is a `usize`, which is not larger than a `u64`.
const WORD_BYTES: usize = size_of::<u64>();

/// Largest number of union cells in one node: 2B - 1 cells in each of the seven regions (Lemma 1).
/// `None` when the product does not fit in `usize`.
pub fn max_union_cells(config: &SortConfig) -> Option<usize> {
    config.max_region_cells().checked_mul(Region::ALL.len())
}

/// Bytes of the metadata that one split node of `K` keys holds during its scatter, or `None` on
/// overflow.
///
/// For `chunks` chunks, `cells` cells and `bins` bins, the model counts:
///
/// - at most one boundary key per cell, and the index of the grid: at most
///   [`INDEX_ENTRIES_PER_CELL`] `u32` values per cell;
/// - one counter per cell for each chunk and for the whole node;
/// - one counter per bin for each chunk;
/// - the chosen [`crate::Partition`]: `bins + 1` first cells, `bins` counts and the bin of each cell;
/// - the [`crate::WorkerOffsets`]: `bins + 1` positions and one `Range<usize>` per chunk and bin;
/// - the cursors of one chunk, which are one `Range<usize>` per bin.
///
/// It counts contents. Structures of constant size, spare capacity, allocator overhead and the
/// candidates that are not chosen are not included.
pub fn node_metadata_bytes<K: SortKey>(cells: usize, bins: usize, chunks: usize) -> Option<usize> {
    let rows = chunks.checked_add(1)?;
    let index = INDEX_ENTRIES_PER_CELL * size_of::<u32>();
    let boundaries = cells.checked_mul(size_of::<K>().checked_add(index)?)?;
    let words = cells
        .checked_mul(rows.checked_add(1)?)?
        .checked_add(bins.checked_mul(chunks.checked_add(3)?)?)?
        .checked_add(2)?;
    let ranges = bins.checked_mul(rows)?;
    words
        .checked_mul(WORD_BYTES)?
        .checked_add(ranges.checked_mul(size_of::<Range<usize>>())?)?
        .checked_add(boundaries)
}

/// Upper bounds on the depth and on the memory of the recursion of one block (METHOD.md, Section 8,
/// R08, R14).
///
/// The plan belongs to the key type `K`, because its sizes depend on the width of the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryPlan<K> {
    keys: usize,
    depth_bound: usize,
    scratch_bytes: usize,
    metadata_bytes: usize,
    total_bytes: usize,
    key: PhantomData<K>,
}

impl<K: SortKey> MemoryPlan<K> {
    /// Plan a block of `keys` keys whose nodes have at most `max_cells` cells, for example
    /// [`max_union_cells`]. `None` when a size does not fit in `usize`.
    ///
    /// - The depth is at most `min(max_depth, keys - 1)` (Lemma 5).
    /// - The scratch is one array of `keys` keys, allocated once for the whole recursion.
    /// - A depth-first path holds the metadata of at most one node per depth. Every node has at most
    ///   `max_cells` cells and bins and at most as many chunks as the root, so the path holds at most
    ///   `depth_bound + 1` times the metadata of such a node.
    pub fn new(keys: usize, config: &SortConfig, max_cells: usize) -> Option<Self> {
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
            key: PhantomData,
        })
    }

    /// The same plan with `bytes` more bytes of metadata, for example for several depth-first paths.
    /// `None` on overflow.
    pub fn with_more_metadata(self, bytes: usize) -> Option<Self> {
        Some(Self {
            metadata_bytes: self.metadata_bytes.checked_add(bytes)?,
            total_bytes: self.total_bytes.checked_add(bytes)?,
            ..self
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
///
/// The scratch has the key type of the plan:
///
/// ```
/// use ralps_core::{reserve_scratch, MemoryBudget, MemoryPlan, SortParameters};
/// let config = SortParameters::default().validate().unwrap();
/// let plan = MemoryPlan::<u32>::new(1_000, &config, 10).unwrap();
/// assert!(reserve_scratch(&plan, MemoryBudget::Unlimited, 0_u32).is_ok());
/// ```
///
/// Another type, which could need more memory than the budget admits, is rejected:
///
/// ```compile_fail,E0308
/// use ralps_core::{reserve_scratch, MemoryBudget, MemoryPlan, SortParameters};
/// let config = SortParameters::default().validate().unwrap();
/// let plan = MemoryPlan::<u32>::new(1_000, &config, 10).unwrap();
/// assert!(reserve_scratch(&plan, MemoryBudget::Unlimited, 0_u64).is_ok());
/// ```
pub fn reserve_scratch<K: SortKey>(
    plan: &MemoryPlan<K>,
    budget: MemoryBudget,
    fill: K,
) -> Result<Vec<K>, LeafReason> {
    if !budget.admits(plan.total_bytes()) {
        return Err(LeafReason::MemoryBudget);
    }
    allocate_scratch(plan.keys(), fill).ok_or(LeafReason::MemoryBudget)
}

#[cfg(test)]
mod tests {
    use std::mem::{size_of, size_of_val};
    use std::ops::Range;

    use crate::WorkerOffsets;

    #[test]
    fn worker_offsets_store_the_ranges_of_the_model() {
        let offsets = WorkerOffsets::new(3, &[[1_u64, 0, 2], [4, 1, 0]], &[3, 5]).unwrap();
        for worker in 0..2 {
            let stored = size_of_val(offsets.worker_ranges(worker));
            assert_eq!(stored, 3 * size_of::<Range<usize>>());
        }
    }
}
