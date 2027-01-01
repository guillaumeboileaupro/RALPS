//! The samplesort on the cells of the correctness matrix (P14.2).

use std::fs;
use std::num::NonZeroUsize;
use std::process::Command;

use ralps_bench::{matrix_distributions, run_cell, GeneratedKey, InputSpec, MATRIX_ORDERS};
use ralps_core::{reference_sort, BlockSettings, CostModel, MemoryBudget, SortParameters};
use ralps_cpu::{samplesort, CpuPool, SampleStats, SAMPLE_MIN_KEYS};

/// Enough keys for a split of the samplesort.
const COUNT: usize = 2 * SAMPLE_MIN_KEYS + 777;

fn settings(detect_presorted: bool, standard_max_keys: usize) -> BlockSettings {
    BlockSettings {
        config: SortParameters::default().validate().unwrap(),
        model: CostModel::default(),
        overdecomposition: NonZeroUsize::MIN,
        tolerance_percent: 10,
        fallback: None,
        budget: MemoryBudget::Unlimited,
        detect_presorted,
        standard_max_keys,
        sampled_splitters: false,
    }
}

/// Every distribution and order of one key type passes both oracles, without and with the remedies. Return the
/// number of cells and of splits.
fn check_type<K: GeneratedKey>(low: K, high: K, large: K, pool: &CpuPool) -> (usize, usize) {
    let (mut cells, mut splits) = (0, 0);
    for (name, distribution) in matrix_distributions(low, high, large) {
        for order in MATRIX_ORDERS {
            let input = InputSpec {
                distribution: distribution.clone(),
                order,
                count: COUNT,
                seed: 9,
            }
            .build()
            .unwrap();
            let keys = input.keys();
            let mut expected = keys.to_vec();
            reference_sort(&mut expected);
            for settings in [settings(false, 0), settings(true, 1_000)] {
                let mut stats = SampleStats::default();
                let result = run_cell(keys, &expected, |work| {
                    stats =
                        samplesort(pool, work, &settings).map_err(|error| format!("{error:?}"))?;
                    Ok(())
                });
                assert_eq!(result, Ok(()), "{} {name} {order:?}", K::NAME);
                cells += 1;
                splits += stats.splits;
            }
        }
    }
    (cells, splits)
}

#[test]
fn every_type_distribution_and_order_passes_and_most_are_split() {
    let pool = CpuPool::new(NonZeroUsize::new(3).unwrap()).unwrap();
    let results = [
        check_type(0_u32, u32::MAX, 1_000_000, &pool),
        check_type(0_u64, u64::MAX, 1_000_000, &pool),
        check_type(i32::MIN, i32::MAX, 1_000_000, &pool),
        check_type(i64::MIN, i64::MAX, 1_000_000, &pool),
        check_type(f32::MIN, f32::MAX, 1e6, &pool),
        check_type(f64::MIN, f64::MAX, 1e6, &pool),
    ];
    for (cells, splits) in results {
        // 11 distributions, 3 orders, without and with the remedies.
        assert_eq!(cells, 11 * 3 * 2);
        // Without the remedies, the cells of every order of a spread distribution are split.
        assert!(splits >= 3 * 8, "{splits} splits");
    }
}

#[test]
fn the_program_runs_the_samplesort_on_every_pool_and_configuration() {
    let directory =
        std::env::temp_dir().join(format!("ralps-samplesort-matrix-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let output = directory.join("matrix.jsonl");
    let result = Command::new(env!("CARGO_BIN_EXE_correctness_matrix"))
        .arg("--samplesort")
        .arg(&output)
        .arg("3")
        .output()
        .unwrap();
    let written = fs::read_to_string(&output).unwrap_or_default();
    let _ = fs::remove_dir_all(&directory);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let rows: Vec<&str> = written
        .lines()
        .filter(|line| line.contains("\"sorter\":"))
        .collect();
    let samplesort = rows
        .iter()
        .filter(|line| line.contains("\"sorter\":\"samplesort-1\""))
        .count();
    // 6 key types, 11 distributions, 3 orders and 2 configurations, each with a samplesort on one worker.
    assert_eq!(samplesort, 6 * 11 * 3 * 2);
    let parallel = rows
        .iter()
        .filter(|line| line.contains("\"sorter\":\"parallel-"))
        .count();
    let sampled = rows
        .iter()
        .filter(|line| line.contains("\"sorter\":\"samplesort-"))
        .count();
    assert_eq!(sampled, parallel);
    assert!(rows.iter().all(|line| line.contains("\"valid\":true")));
}
