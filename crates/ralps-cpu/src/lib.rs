//! CPU execution: private counts, offsets, scratch buffers and leaf sorting.
//!
//! This crate must not depend on the GPU crate. It contains the pool of worker threads, the
//! private histograms of the chunks of a node, their sum, and the parallel recursion of a block.

mod count;
mod pool;
mod reduce;
mod schedule;

pub use count::count_chunks;
pub use pool::{CpuPool, PoolError};
pub use reduce::reduce_counts;
pub use schedule::{block_plan, sort_block};
