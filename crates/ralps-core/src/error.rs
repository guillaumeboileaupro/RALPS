use std::error::Error;
use std::fmt;

use crate::MAX_DEPTH_LIMIT;

/// A parameter combination that the method does not support.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigError {
    TooFewIntervals {
        grid_intervals: usize,
    },
    TooManyIntervals {
        grid_intervals: usize,
    },
    SmallNodeBelowIntervals {
        small_node_keys: usize,
        grid_intervals: usize,
    },
    ChunkBelowIntervals {
        chunk_keys: usize,
        grid_intervals: usize,
    },
    DepthAboveLimit {
        max_depth: usize,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewIntervals { grid_intervals } => {
                write!(f, "grid_intervals must be at least 2, got {grid_intervals}")
            }
            Self::TooManyIntervals { grid_intervals } => {
                write!(
                    f,
                    "grid_intervals is too large to count cells: {grid_intervals}"
                )
            }
            Self::SmallNodeBelowIntervals {
                small_node_keys,
                grid_intervals,
            } => write!(
                f,
                "small_node_keys ({small_node_keys}) must be at least grid_intervals \
                 ({grid_intervals})"
            ),
            Self::ChunkBelowIntervals {
                chunk_keys,
                grid_intervals,
            } => write!(
                f,
                "chunk_keys ({chunk_keys}) must be at least grid_intervals ({grid_intervals})"
            ),
            Self::DepthAboveLimit { max_depth } => {
                write!(
                    f,
                    "max_depth must be at most {MAX_DEPTH_LIMIT}, got {max_depth}"
                )
            }
        }
    }
}

impl Error for ConfigError {}

/// A broken internal contract from Sections 4 and 6 of METHOD.md. It indicates a defect in RALPS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContractViolation {
    /// A key is below the first boundary or above the last one.
    KeyOutsideBounds,
    /// Boundaries are unsorted or repeated in the total order, or two grids do not match.
    InvalidBoundaries,
    /// Counts do not sum to the number of keys.
    CountMismatch,
    /// A count, offset or size does not fit its type.
    ArithmeticOverflow,
    /// The output buffer is shorter than the input.
    OutputTooSmall,
    /// A worker has more keys for a bin than it counted.
    RangeExhausted { worker: usize, bin: usize },
    /// The sorted leaves are not in position order or do not cover the block exactly once.
    InvalidLeaves,
}

impl fmt::Display for ContractViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KeyOutsideBounds => f.write_str("a key is outside the region bounds"),
            Self::InvalidBoundaries => {
                f.write_str("boundaries are unsorted, repeated or do not match")
            }
            Self::CountMismatch => f.write_str("counts do not match the number of keys"),
            Self::ArithmeticOverflow => f.write_str("a count, offset or size overflowed"),
            Self::OutputTooSmall => f.write_str("the output buffer is shorter than the input"),
            Self::RangeExhausted { worker, bin } => {
                write!(
                    f,
                    "worker {worker} exhausted its reserved range for bin {bin}"
                )
            }
            Self::InvalidLeaves => f.write_str("the leaves do not cover the block exactly once"),
        }
    }
}

impl Error for ContractViolation {}

/// Failure of a sort call. No output of a failed call is a valid result.
///
/// A rejected split is not an error, because the leaf sort handles it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortError {
    InvalidConfig(ConfigError),
    Internal(ContractViolation),
}

impl fmt::Display for SortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfig(_) => f.write_str("invalid sort configuration"),
            Self::Internal(_) => f.write_str("internal sort contract violated"),
        }
    }
}

impl Error for SortError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidConfig(error) => Some(error),
            Self::Internal(violation) => Some(violation),
        }
    }
}

impl From<ConfigError> for SortError {
    fn from(error: ConfigError) -> Self {
        Self::InvalidConfig(error)
    }
}

impl From<ContractViolation> for SortError {
    fn from(violation: ContractViolation) -> Self {
        Self::Internal(violation)
    }
}
