//! CPU execution: private counts, offsets, scratch buffers and leaf sorting.
//!
//! This crate must not depend on the GPU crate. It currently contains only the pool of worker threads.

mod pool;

pub use pool::{CpuPool, PoolError};
