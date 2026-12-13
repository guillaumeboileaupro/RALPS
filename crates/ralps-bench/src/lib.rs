//! Input generators, manifests, baselines and raw results.
//!
//! No other crate may depend on this one. It currently contains the seeded generators: uniform,
//! log-uniform, normal, lognormal, exponential, Pareto, Zipf, multimodal, duplicates and constant.

mod error;
mod key;
mod math;
mod mixture;
mod normal;
mod random;
mod skewed;
mod uniform;

pub use error::GeneratorError;
pub use key::GeneratedKey;
pub use mixture::{constant, duplicates, multimodal, Mode};
pub use normal::{log_normal, normal};
pub use skewed::{exponential, pareto, zipf};
pub use uniform::{log_uniform, uniform};
