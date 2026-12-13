//! Numeric ordering, bounds, grids, exact histograms and candidate scoring.
//!
//! This crate must not depend on threads or on a device runtime. It currently contains only the
//! validated configuration and the error types.

mod config;
mod error;

pub use config::{SortConfig, SortParameters, MAX_DEPTH_LIMIT};
pub use error::{ConfigError, ContractViolation, SortError};
