//! Checks the measurements of worker scaling (BENCHMARKS.md, R10). Times are not checked, because they
//! depend on the machine.

use std::num::NonZeroUsize;

use ralps_bench::{measure, quartiles, time_root_split, uniform, RootSplit, Sorter};
use ralps_core::{BlockSettings, CostModel, MemoryBudget, SortKey, SortParameters};

fn count(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).unwrap()
}

fn settings() -> BlockSettings {
    let parameters = SortParameters {
        grid_intervals: 8,
        small_node_keys: 64,
        chunk_keys: 500,
        max_depth: 6,
    };
    BlockSettings {
        config: parameters.validate().unwrap(),
        model: CostModel {
            workers: count(8),
            ..CostModel::default()
        },
        overdecomposition: count(2),
        tolerance_percent: 10,
        fallback: None,
        budget: MemoryBudget::Unlimited,
        detect_presorted: false,
        standard_max_keys: 0,
        sampled_splitters: false,
    }
}

fn sorters() -> [Sorter; 4] {
    [
        Sorter::Reference,
        Sorter::Sequential,
        Sorter::Parallel(count(1)),
        Sorter::Parallel(count(3)),
    ]
}

#[test]
fn every_sorter_is_measured_on_the_same_recursion() {
    let keys = uniform(0_u64, u64::MAX, 10_000, 42).unwrap();
    let before = keys.clone();
    let results = measure(&keys, &settings(), &sorters(), 2, 5, 42).unwrap();
    assert_eq!(keys, before);
    let measured: Vec<Sorter> = results.iter().map(|result| result.sorter).collect();
    assert_eq!(measured, sorters());
    for result in &results {
        // The two warm-up rounds are not kept.
        assert_eq!(result.elapsed_ns.len(), 5);
        assert!(result.elapsed_ns.iter().all(|&time| time > 0));
    }
    let shape = |index: usize| {
        let result = &results[index];
        (result.splits, result.leaves, result.largest_sorted_leaf)
    };
    assert_eq!(shape(0), (0, 1, 10_000));
    let (splits, leaves, largest) = shape(1);
    assert!(splits > 0 && leaves > 8 && largest < 10_000);
    assert_eq!(shape(2), shape(1));
    assert_eq!(shape(3), shape(1));
}

#[test]
fn special_inputs_are_measured() {
    fn check<K: SortKey>(keys: &[K]) -> Vec<usize> {
        let results = measure(keys, &settings(), &sorters(), 0, 1, 1).unwrap();
        results
            .iter()
            .map(|result| result.largest_sorted_leaf)
            .collect()
    }
    // A constant or empty block needs no sort, and NaNs are compared by their bits.
    assert_eq!(check(&[7_u32; 3_000]), [3_000, 0, 0, 0]);
    assert_eq!(check::<u64>(&[]), [0; 4]);
    assert_eq!(check(&[f32::NAN, -f32::NAN, 0.0, -0.0]), [4; 4]);
    // Without repetition, there is no time.
    let results = measure(&[2_u64, 1], &settings(), &sorters(), 1, 0, 1).unwrap();
    assert!(results.iter().all(|result| result.elapsed_ns.is_empty()));
}

#[test]
fn quartiles_are_interpolated() {
    assert_eq!(quartiles(&[]), None);
    assert_eq!(quartiles(&[5]), Some([5.0; 3]));
    assert_eq!(quartiles(&[40, 10, 30, 20]), Some([17.5, 25.0, 32.5]));
    assert_eq!(quartiles(&[5, 1, 4, 2, 3]), Some([2.0, 3.0, 4.0]));
}

#[test]
fn the_passes_of_the_first_split_are_timed() {
    let keys = uniform(0_u64, u64::MAX, 10_000, 42).unwrap();
    let split = time_root_split(&keys, &settings()).unwrap();
    assert_eq!(split.count_passes, 1);
    assert!(split.bounds_ns > 0 && split.count_ns > 0 && split.scatter_ns > 0);
    assert!(split.bounds_ns + split.count_ns + split.scatter_ns <= split.total_ns);
    // The root of a constant block is not profiled.
    let split = time_root_split(&[7_u64; 3_000], &settings()).unwrap();
    assert_eq!(split, RootSplit::default());
}
