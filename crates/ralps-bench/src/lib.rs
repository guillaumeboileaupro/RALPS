//! Input generators, manifests, baselines and raw results.
//!
//! No other crate may depend on this one. It currently contains the seeded uniform, log-uniform,
//! normal and lognormal generators.

mod error;
mod key;
mod math;
mod normal;
mod random;
mod uniform;

pub use error::GeneratorError;
pub use key::GeneratedKey;
pub use normal::{log_normal, normal};
pub use uniform::{log_uniform, uniform};
