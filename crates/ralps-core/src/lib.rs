//! Numeric ordering, bounds, grids, exact histograms and candidate scoring.
//!
//! This crate must not depend on threads or on a device runtime. It currently contains the
//! validated configuration, the error types, the key order and the reference oracle.

mod config;
mod error;
mod key;
mod oracle;

pub use config::{SortConfig, SortParameters, MAX_DEPTH_LIMIT};
pub use error::{ConfigError, ContractViolation, SortError};
pub use key::SortKey;
pub use oracle::{check_sorted, reference_sort, OracleMismatch};
