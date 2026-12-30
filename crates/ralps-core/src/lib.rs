//! Numeric ordering, bounds, grids, exact histograms and candidate scoring.
//!
//! This crate must not depend on threads or on a device runtime. It currently contains the
//! validated configuration, the error types, the key order, the reference oracle, the region bounds,
//! the union of the linear and geometric grids, its exact histogram, both marginals and the output
//! offsets of the bins and of each worker in each bin, the scalar scatter, the primary and scratch
//! buffers with their final reconciliation, the target load, the uncalibrated cost score of a
//! split, the partitions of contiguous cells with the choice among them, the quantile and radix
//! fallback boundaries, the reasons that make a node a leaf, the depth and memory bounds of a
//! block, and the sequential recursion that assembles these parts.

mod bounds;
mod buffers;
mod config;
mod cost;
mod error;
mod fallback;
mod grid;
mod histogram;
mod key;
mod memory;
mod node;
mod offsets;
mod oracle;
mod partition;
mod recursion;
mod scatter;

pub use bounds::{Bounds, KeyRange, Region};
pub use buffers::{allocate_scratch, Buffer, Buffers, Leaf};
pub use config::{SortConfig, SortParameters, MAX_DEPTH_LIMIT};
pub use cost::{CostModel, SplitEstimate, TargetLoad};
pub use error::{ConfigError, ContractViolation, SortError};
pub use fallback::{quantile_candidates, radix_candidates, sample_keys, MAX_DIGIT_BITS};
pub use grid::{geometric_candidates, linear_candidates, RegionGrid, INDEX_ENTRIES_PER_CELL};
pub use histogram::{BlockGrid, Histogram};
pub use key::SortKey;
pub use memory::{max_union_cells, node_metadata_bytes, reserve_scratch, MemoryBudget, MemoryPlan};
pub use node::{check_node, choose_split, key_order, order_reason, presorted, LeafReason};
pub use offsets::{BinOffsets, WorkerOffsets};
pub use oracle::{check_sorted, reference_sort, OracleMismatch};
pub use partition::{choose_partition, Partition};
pub use recursion::{
    open_block, presorted_leaf, presorted_leaf_by, sort_block, sort_single_leaf, standard_leaf,
    BlockLeaf, BlockNode, BlockSettings, BlockStats, Fallback, NodeSteps, Sequential,
    SAMPLE_KEYS_PER_CELL,
};
pub use scatter::{check_scatter, scatter};
