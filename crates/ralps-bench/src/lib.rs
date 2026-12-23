//! Input generators, manifests, baselines and raw results.
//!
//! No other crate may depend on this one. It currently contains the seeded generators: uniform,
//! log-uniform, normal, lognormal, exponential, Pareto, Zipf, multimodal, duplicates, constant and
//! clusters. The keys of any generator can be arranged in ascending or descending order.
//!
//! [`InputSpec`] describes an input completely. It builds an [`Input`], which has the keys, their
//! SHA-256 and the line that records them in a manifest.
//!
//! [`measure`] times the sorts of one input. The program `worker_scaling` uses it and writes the raw times.
//! [`time_recursion`] and [`time_kernels`] time the parts of the recursion on one thread, for the program
//! `scalar_profile`.

mod cache;
mod error;
mod input;
mod key;
mod math;
mod mixture;
mod normal;
mod order;
mod profile;
mod random;
mod scaling;
mod sha256;
mod skewed;
mod uniform;

pub use cache::{time_memory_passes, MemoryPasses};
pub use error::GeneratorError;
pub use input::{hash_keys, Distribution, Input, InputSpec, Order};
pub use key::GeneratedKey;
pub use mixture::{clusters, constant, duplicates, multimodal, Mode};
pub use normal::{log_normal, normal};
pub use order::{ascending, descending};
pub use profile::{time_kernels, time_recursion, Kernels, RecursionProfile};
pub use scaling::{
    measure, quartiles, time_root_split, Measurement, RootSplit, ScalingError, Sorter,
};
pub use skewed::{exponential, pareto, zipf};
pub use uniform::{log_uniform, uniform};
