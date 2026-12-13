use crate::ConfigError;

/// Largest accepted `max_depth`.
///
/// Lemma 7 of METHOD.md needs at most 64 levels for 64-bit integers, even with two intervals. The
/// limit also bounds the call stack of a recursive implementation.
pub const MAX_DEPTH_LIMIT: usize = 64;

/// Unchecked parameters. Call [`SortParameters::validate`] to obtain a [`SortConfig`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortParameters {
    /// Intervals in each of the linear and geometric grids (B in METHOD.md).
    pub grid_intervals: usize,
    /// Nodes with at most this many keys go directly to the leaf sort (s in METHOD.md).
    pub small_node_keys: usize,
    /// Largest number of keys in one parallel chunk (g in METHOD.md).
    pub chunk_keys: usize,
    /// Nodes at this depth are leaves. The root has depth 0.
    pub max_depth: usize,
}

impl SortParameters {
    /// Check every constraint. When several fail, the error describes the first one in field order.
    pub fn validate(self) -> Result<SortConfig, ConfigError> {
        let Self {
            grid_intervals,
            small_node_keys,
            chunk_keys,
            max_depth,
        } = self;
        if grid_intervals < 2 {
            return Err(ConfigError::TooFewIntervals { grid_intervals });
        }
        if grid_intervals.checked_mul(2).is_none() {
            return Err(ConfigError::TooManyIntervals { grid_intervals });
        }
        if small_node_keys < grid_intervals {
            return Err(ConfigError::SmallNodeBelowIntervals {
                small_node_keys,
                grid_intervals,
            });
        }
        if chunk_keys < grid_intervals {
            return Err(ConfigError::ChunkBelowIntervals {
                chunk_keys,
                grid_intervals,
            });
        }
        if max_depth > MAX_DEPTH_LIMIT {
            return Err(ConfigError::DepthAboveLimit { max_depth });
        }
        Ok(SortConfig(self))
    }
}

/// Starting values for experiments. They are not calibrated and carry no performance claim.
impl Default for SortParameters {
    fn default() -> Self {
        Self {
            grid_intervals: 256,
            small_node_keys: 4_096,
            chunk_keys: 65_536,
            max_depth: 8,
        }
    }
}

/// Parameters that satisfy the conditions of Lemmas 5, 7 and 9 of METHOD.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortConfig(SortParameters);

impl SortConfig {
    pub fn grid_intervals(&self) -> usize {
        self.0.grid_intervals
    }

    pub fn small_node_keys(&self) -> usize {
        self.0.small_node_keys
    }

    pub fn chunk_keys(&self) -> usize {
        self.0.chunk_keys
    }

    pub fn max_depth(&self) -> usize {
        self.0.max_depth
    }

    /// Largest number of union cells in one region, 2B - 1 (Lemma 1). Validation rules out overflow.
    pub fn max_region_cells(&self) -> usize {
        2 * self.0.grid_intervals - 1
    }
}

impl TryFrom<SortParameters> for SortConfig {
    type Error = ConfigError;

    fn try_from(parameters: SortParameters) -> Result<Self, Self::Error> {
        parameters.validate()
    }
}
