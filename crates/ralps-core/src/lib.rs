//! Numeric ordering, bounds, grids, exact histograms and candidate scoring.
//!
//! This crate must not depend on threads or on a device runtime. It currently contains the
//! validated configuration, the error types, the key order, the reference oracle and the region bounds.

mod bounds;
mod config;
mod error;
mod key;
mod oracle;

pub use bounds::{Bounds, KeyRange, Region};
pub use config::{SortConfig, SortParameters, MAX_DEPTH_LIMIT};
pub use error::{ConfigError, ContractViolation, SortError};
pub use key::SortKey;
pub use oracle::{check_sorted, reference_sort, OracleMismatch};
