//! CPU execution: private counts, offsets, scratch buffers and leaf sorting.
//!
//! This crate must not depend on the GPU crate. It contains the pool of worker threads, the
//! private histograms of the chunks of a node, their sum, the parallel scatter, the parallel recursion
//! of a block, and the detection of the instruction sets.

mod count;
mod isa;
mod pool;
mod reduce;
mod scatter;
mod schedule;

pub use count::count_chunks;
pub use isa::{Isa, SupportedIsa, UnsupportedIsa};
pub use pool::{CpuPool, PoolError};
pub use reduce::reduce_counts;
pub use scatter::scatter_chunks;
pub use schedule::{block_plan, key_order_chunks, sort_block};
