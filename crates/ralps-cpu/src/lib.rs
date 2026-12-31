//! CPU execution: private counts, offsets, scratch buffers and leaf sorting.
//!
//! This crate must not depend on the GPU crate. It contains the pool of worker threads, the
//! private histograms of the chunks of a node, their sum, the parallel scatter, the parallel recursion
//! of a block, a parallel samplesort, and the detection of the instruction sets.

mod count;
mod isa;
mod pool;
mod reduce;
mod samplesort;
mod scatter;
mod schedule;

pub use count::count_chunks;
pub use isa::{Isa, SupportedIsa, UnsupportedIsa};
pub use pool::{CpuPool, PoolError};
pub use reduce::reduce_counts;
pub use samplesort::{samplesort, SampleStats, SAMPLE_BUCKETS, SAMPLE_MIN_KEYS};
pub use scatter::scatter_chunks;
pub use schedule::{block_plan, key_order_chunks, sort_block};

/// Value of [`ralps_core::BlockSettings::standard_max_keys`] measured on the development laptop with 12
/// workers (P13.2, docs/research/34-standard-threshold.md): the largest measured size below the first size at
/// which the parallel recursion beats the standard sort on one of the 13 inputs of the scaling matrix.
/// `experiments/standard_threshold.py --check` recomputes it from the raw file. It is not a default: the
/// settings keep 0 unless a caller sets it, and other machines need their own measurement.
pub const MEASURED_STANDARD_MAX_KEYS: usize = 100_000;
