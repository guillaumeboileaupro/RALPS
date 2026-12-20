//! CPU execution: private counts, offsets, scratch buffers and leaf sorting.
//!
//! This crate must not depend on the GPU crate. It currently contains the pool of worker threads, the
//! private histograms of the chunks of a node and their sum.

mod count;
mod pool;
mod reduce;

pub use count::count_chunks;
pub use pool::{CpuPool, PoolError};
pub use reduce::reduce_counts;
