use std::error::Error;

use ralps_core::{
    ConfigError, ContractViolation, SortConfig, SortError, SortParameters, MAX_DEPTH_LIMIT,
};

const VALID: SortParameters = SortParameters {
    grid_intervals: 4,
    small_node_keys: 8,
    chunk_keys: 16,
    max_depth: 3,
};

#[test]
fn valid_parameters_are_kept_unchanged() {
    let config = VALID.validate().unwrap();
    assert_eq!(config.grid_intervals(), 4);
    assert_eq!(config.small_node_keys(), 8);
    assert_eq!(config.chunk_keys(), 16);
    assert_eq!(config.max_depth(), 3);
    assert_eq!(config.max_region_cells(), 7);
    assert_eq!(SortConfig::try_from(VALID), Ok(config));
}

#[test]
fn default_parameters_are_valid() {
    assert!(SortParameters::default().validate().is_ok());
}

#[test]
fn acceptance_matches_the_documented_conditions_exactly() {
    for grid_intervals in 0..6 {
        for small_node_keys in 0..7 {
            for chunk_keys in 0..7 {
                for max_depth in [0, 1, MAX_DEPTH_LIMIT, MAX_DEPTH_LIMIT + 1, usize::MAX] {
                    let parameters = SortParameters {
                        grid_intervals,
                        small_node_keys,
                        chunk_keys,
                        max_depth,
                    };
                    let expected = grid_intervals >= 2
                        && small_node_keys >= grid_intervals
                        && chunk_keys >= grid_intervals
                        && max_depth <= 64;
                    assert_eq!(parameters.validate().is_ok(), expected, "{parameters:?}");
                }
            }
        }
    }
}

#[test]
fn each_invalid_parameter_has_a_specific_error() {
    let error = |parameters: SortParameters| parameters.validate().unwrap_err();
    assert_eq!(
        error(SortParameters {
            grid_intervals: 1,
            ..VALID
        }),
        ConfigError::TooFewIntervals { grid_intervals: 1 }
    );
    assert_eq!(
        error(SortParameters {
            small_node_keys: 3,
            ..VALID
        }),
        ConfigError::SmallNodeBelowIntervals {
            small_node_keys: 3,
            grid_intervals: 4
        }
    );
    assert_eq!(
        error(SortParameters {
            chunk_keys: 0,
            ..VALID
        }),
        ConfigError::ChunkBelowIntervals {
            chunk_keys: 0,
            grid_intervals: 4
        }
    );
    assert_eq!(
        error(SortParameters {
            max_depth: 65,
            ..VALID
        }),
        ConfigError::DepthAboveLimit { max_depth: 65 }
    );
    // The first failed constraint in field order is reported.
    let all_invalid = SortParameters {
        grid_intervals: 0,
        small_node_keys: 0,
        chunk_keys: 0,
        max_depth: usize::MAX,
    };
    assert_eq!(
        error(all_invalid),
        ConfigError::TooFewIntervals { grid_intervals: 0 }
    );
}

#[test]
fn cell_count_cannot_overflow() {
    let parameters = |grid_intervals| SortParameters {
        grid_intervals,
        small_node_keys: usize::MAX,
        chunk_keys: usize::MAX,
        max_depth: 0,
    };
    let largest = usize::MAX / 2;
    let config = parameters(largest).validate().unwrap();
    assert_eq!(config.max_region_cells(), usize::MAX - 2);
    assert_eq!(
        parameters(largest + 1).validate(),
        Err(ConfigError::TooManyIntervals {
            grid_intervals: largest + 1
        })
    );
}

#[test]
fn sort_errors_keep_their_cause() {
    fn configure(parameters: SortParameters) -> Result<SortConfig, SortError> {
        Ok(parameters.validate()?)
    }
    let error = configure(SortParameters {
        grid_intervals: 0,
        ..VALID
    })
    .unwrap_err();
    let cause = ConfigError::TooFewIntervals { grid_intervals: 0 };
    assert_eq!(error, SortError::InvalidConfig(cause));
    assert_eq!(error.source().unwrap().to_string(), cause.to_string());

    let violation = ContractViolation::RangeExhausted { worker: 2, bin: 5 };
    let error = SortError::from(violation);
    assert_eq!(error, SortError::Internal(violation));
    assert_eq!(
        error.source().unwrap().to_string(),
        "worker 2 exhausted its reserved range for bin 5"
    );
}

#[test]
fn configuration_messages_name_the_parameter_and_its_value() {
    let message = |parameters: SortParameters| parameters.validate().unwrap_err().to_string();
    assert_eq!(
        message(SortParameters {
            small_node_keys: 3,
            ..VALID
        }),
        "small_node_keys (3) must be at least grid_intervals (4)"
    );
    assert_eq!(
        message(SortParameters {
            max_depth: 99,
            ..VALID
        }),
        "max_depth must be at most 64, got 99"
    );
}

#[test]
fn errors_can_cross_threads() {
    fn assert_error<E: Error + Send + Sync + 'static>() {}
    assert_error::<ConfigError>();
    assert_error::<ContractViolation>();
    assert_error::<SortError>();
}
