//! The correctness matrix (P11.1): every sorter on every input, checked by two oracles.
//!
//! A cell is one sorter on one input. Its output must pass `check_sorted`, which compares neighbouring keys and the
//! sorted bit patterns of the input and the output without sorting with the reference, and it must equal the bits of
//! `reference_sort`. A sorter that returns an error or panics fails its cell; the matrix goes on.

use std::any::Any;
use std::fmt;
use std::panic::{catch_unwind, AssertUnwindSafe};

use ralps_core::{check_sorted, OracleMismatch, SortKey};

use crate::{Distribution, GeneratedKey, Mode, Order};

/// Why a cell of the matrix failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CellFailure {
    /// The sorter returned an error.
    Error(String),
    /// The sorter panicked.
    Panic(String),
    /// The output is not a sorted permutation of the input.
    Oracle(OracleMismatch),
    /// The output differs from the bits of `reference_sort`, first at this position.
    DiffersFromReference { index: usize },
}

impl fmt::Display for CellFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Error(message) => write!(f, "error: {message}"),
            Self::Panic(message) => write!(f, "panic: {message}"),
            Self::Oracle(mismatch) => write!(f, "oracle: {mismatch:?}"),
            Self::DiffersFromReference { index } => {
                write!(f, "differs from the reference sort at {index}")
            }
        }
    }
}

/// Check `output`, a sort of `input`, against both oracles. `expected` is `input` sorted by `reference_sort`.
pub fn check_output<K: SortKey>(
    input: &[K],
    expected: &[K],
    output: &[K],
) -> Result<(), CellFailure> {
    check_sorted(input, output).map_err(CellFailure::Oracle)?;
    let differs = |(output, expected): (&K, &K)| output.key_bits() != expected.key_bits();
    match output.iter().zip(expected).position(differs) {
        Some(index) => Err(CellFailure::DiffersFromReference { index }),
        None if output.len() != expected.len() => Err(CellFailure::DiffersFromReference {
            index: output.len().min(expected.len()),
        }),
        None => Ok(()),
    }
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "a panic without a message".to_string()
    }
}

/// Run `sort` on a copy of `input` and check its output. An error or a panic of `sort` is a failure of the cell.
pub fn run_cell<K: SortKey>(
    input: &[K],
    expected: &[K],
    sort: impl FnOnce(&mut [K]) -> Result<(), String>,
) -> Result<(), CellFailure> {
    let mut work = input.to_vec();
    match catch_unwind(AssertUnwindSafe(|| sort(&mut work))) {
        Err(payload) => Err(CellFailure::Panic(panic_message(payload.as_ref()))),
        Ok(Err(message)) => Err(CellFailure::Error(message)),
        Ok(Ok(())) => check_output(input, expected, &work),
    }
}

/// The orders of the matrix.
pub const MATRIX_ORDERS: [Order; 3] = [Order::Generated, Order::Ascending, Order::Descending];

/// The eleven distributions of BENCHMARKS.md for one key type, with `low` and `high` its extremes and `large` a
/// value far from both. Sorted and reverse inputs come from [`MATRIX_ORDERS`].
pub fn matrix_distributions<K: GeneratedKey>(
    low: K,
    high: K,
    large: K,
) -> Vec<(&'static str, Distribution<K>)> {
    let modes = vec![
        Mode {
            mean: 1e3,
            deviation: 1e2,
            weight: 1.0,
        },
        Mode {
            mean: 1e9,
            deviation: 1e6,
            weight: 0.5,
        },
    ];
    vec![
        ("uniform", Distribution::Uniform { low, high }),
        ("log-uniform", Distribution::LogUniform { low: large, high }),
        (
            "normal",
            Distribution::Normal {
                mean: 0.0,
                deviation: 1e8,
            },
        ),
        (
            "lognormal",
            Distribution::LogNormal {
                log_mean: 10.0,
                log_deviation: 2.0,
            },
        ),
        ("exponential", Distribution::Exponential { mean: 1e6 }),
        (
            "pareto",
            Distribution::Pareto {
                minimum: 1.0,
                shape: 1.0,
            },
        ),
        (
            "zipf",
            Distribution::Zipf {
                ranks: 1_000_000,
                exponent: 1.0,
            },
        ),
        ("multimodal", Distribution::Multimodal { modes }),
        (
            "duplicates",
            Distribution::Duplicates {
                values: vec![low, large, high],
            },
        ),
        ("constant", Distribution::Constant { key: large }),
        (
            "clusters",
            Distribution::Clusters {
                ranges: vec![(low, low), (large, large), (large, high)],
            },
        ),
    ]
}
