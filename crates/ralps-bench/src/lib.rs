//! Input generators, manifests, baselines and raw results.
//!
//! No other crate may depend on this one. It currently contains the seeded uniform and log-uniform
//! generators.

mod error;
mod random;
mod uniform;

pub use error::GeneratorError;
pub use uniform::{log_uniform, uniform, GeneratedKey};
