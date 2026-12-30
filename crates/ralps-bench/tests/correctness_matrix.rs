//! The cells of the correctness matrix of P11.1: real sorters pass, and wrong outputs are caught.

use std::num::NonZeroUsize;

use ralps_bench::{
    check_output, matrix_distributions, run_cell, CellFailure, GeneratedKey, InputSpec,
    MATRIX_ORDERS,
};
use ralps_core::{
    reference_sort, BlockSettings, CostModel, Fallback, MemoryBudget, OracleMismatch,
    SortParameters,
};
use ralps_cpu::CpuPool;

const COUNT: usize = 3_000;

fn settings() -> BlockSettings {
    BlockSettings {
        config: SortParameters {
            grid_intervals: 16,
            small_node_keys: 64,
            chunk_keys: 512,
            max_depth: 8,
        }
        .validate()
        .unwrap(),
        model: CostModel {
            workers: NonZeroUsize::new(3).unwrap(),
            ..CostModel::default()
        },
        overdecomposition: NonZeroUsize::new(4).unwrap(),
        tolerance_percent: 10,
        fallback: Some(Fallback {
            sample_keys: 256,
            quantile_bins: 32,
            digit_bits: 6,
        }),
        budget: MemoryBudget::Unlimited,
        detect_presorted: false,
        standard_max_keys: 0,
        sampled_splitters: false,
    }
}

/// Every distribution and order of one key type passes with the sequential and the parallel recursion.
fn check_type<K: GeneratedKey>(low: K, high: K, large: K, pool: &CpuPool) -> usize {
    let settings = settings();
    let mut cells = 0;
    for (name, distribution) in matrix_distributions(low, high, large) {
        for order in MATRIX_ORDERS {
            let input = InputSpec {
                distribution: distribution.clone(),
                order,
                count: COUNT,
                seed: 5,
            }
            .build()
            .unwrap();
            let keys = input.keys();
            let mut expected = keys.to_vec();
            reference_sort(&mut expected);
            let sequential = |work: &mut [K]| {
                ralps_core::sort_block(work, &settings, |_| {})
                    .map(|_| ())
                    .map_err(|error| format!("{error:?}"))
            };
            let parallel = |work: &mut [K]| {
                ralps_cpu::sort_block(pool, work, &settings, |_| {})
                    .map(|_| ())
                    .map_err(|error| format!("{error:?}"))
            };
            for (sorter, result) in [
                ("sequential", run_cell(keys, &expected, sequential)),
                ("parallel", run_cell(keys, &expected, parallel)),
            ] {
                assert_eq!(result, Ok(()), "{} {name} {order:?} {sorter}", K::NAME);
                cells += 1;
            }
        }
    }
    cells
}

#[test]
fn every_type_distribution_and_order_passes() {
    let pool = CpuPool::new(NonZeroUsize::new(3).unwrap()).unwrap();
    let cells = check_type(0_u32, u32::MAX, 1_000_000, &pool)
        + check_type(0_u64, u64::MAX, 1_000_000, &pool)
        + check_type(i32::MIN, i32::MAX, 1_000_000, &pool)
        + check_type(i64::MIN, i64::MAX, 1_000_000, &pool)
        + check_type(f32::MIN, f32::MAX, 1e6, &pool)
        + check_type(f64::MIN, f64::MAX, 1e6, &pool);
    // 6 types, 11 distributions, 3 orders, 2 sorters.
    assert_eq!(cells, 6 * 11 * 3 * 2);
}

/// Floats whose order depends on the sign of zero and on NaN payloads.
fn floats() -> Vec<f64> {
    let nan = |payload: u64| f64::from_bits(0x7ff8_0000_0000_0000 | payload);
    vec![
        3.0,
        nan(5),
        -0.0,
        0.0,
        f64::NEG_INFINITY,
        nan(1),
        -2.5,
        0.0,
        -0.0,
        f64::INFINITY,
        7.0,
        3.0,
    ]
}

fn sorted(keys: &[f64]) -> Vec<f64> {
    let mut keys = keys.to_vec();
    reference_sort(&mut keys);
    keys
}

#[test]
fn wrong_outputs_are_caught() {
    let input = floats();
    let expected = sorted(&input);
    let cell = |sort: fn(&mut [f64]) -> Result<(), String>| run_cell(&input, &expected, sort);
    assert_eq!(
        cell(|keys| {
            reference_sort(keys);
            Ok(())
        }),
        Ok(())
    );
    // Not sorted at all.
    assert!(matches!(
        cell(|_| Ok(())),
        Err(CellFailure::Oracle(OracleMismatch::OutOfOrder { .. }))
    ));
    // A key lost and another repeated.
    let lost = cell(|keys| {
        reference_sort(keys);
        keys[keys.len() - 1] = keys[keys.len() - 2];
        Ok(())
    });
    assert_eq!(lost, Err(CellFailure::Oracle(OracleMismatch::KeysChanged)));
    // -0.0 after 0.0: equal as numbers, not in the total order.
    let zeros = cell(|keys| {
        reference_sort(keys);
        let negative = keys
            .iter()
            .position(|key| key.to_bits() == (-0.0_f64).to_bits())
            .unwrap();
        let positive = keys
            .iter()
            .position(|key| key.to_bits() == 0.0_f64.to_bits())
            .unwrap();
        keys.swap(negative, positive);
        Ok(())
    });
    assert!(matches!(
        zeros,
        Err(CellFailure::Oracle(OracleMismatch::OutOfOrder { .. }))
    ));
    // A NaN payload changed: still sorted, but not the same keys.
    let payload = cell(|keys| {
        reference_sort(keys);
        let last = keys.len() - 1;
        keys[last] = f64::from_bits(keys[last].to_bits() ^ 2);
        Ok(())
    });
    assert_eq!(
        payload,
        Err(CellFailure::Oracle(OracleMismatch::KeysChanged))
    );
    // A sorter that fails, or panics, fails its cell and the caller goes on.
    assert_eq!(
        cell(|_| Err("no device".to_string())),
        Err(CellFailure::Error("no device".to_string()))
    );
    assert_eq!(
        cell(|_| panic!("the sorter broke")),
        Err(CellFailure::Panic("the sorter broke".to_string()))
    );
    assert_eq!(
        cell(|keys| {
            let count = keys.len();
            panic!("{count} keys");
        }),
        Err(CellFailure::Panic("12 keys".to_string()))
    );
}

#[test]
fn the_second_oracle_compares_the_bits_of_the_reference() {
    let input = floats();
    let output = sorted(&input);
    // A wrong reference is caught by the comparison of bits even though the output itself is a sorted permutation.
    let mut wrong = output.clone();
    wrong[4] = f64::from_bits(wrong[4].to_bits() ^ 1);
    assert_eq!(
        check_output(&input, &wrong, &output),
        Err(CellFailure::DiffersFromReference { index: 4 })
    );
    let short = &output[..output.len() - 1];
    assert_eq!(
        check_output(&input, short, &output),
        Err(CellFailure::DiffersFromReference { index: short.len() })
    );
    assert_eq!(check_output(&input, &output, &output), Ok(()));
    // An empty input and its empty output.
    assert_eq!(check_output::<u64>(&[], &[], &[]), Ok(()));
}
