//! CPU execution: private counts, offsets, scratch buffers and leaf sorting.
//!
//! This crate must not depend on the GPU crate. It currently contains the pool of worker threads and the
//! private histograms of the chunks of a node.

mod count;
mod pool;

pub use count::count_chunks;
pub use pool::{CpuPool, PoolError};
