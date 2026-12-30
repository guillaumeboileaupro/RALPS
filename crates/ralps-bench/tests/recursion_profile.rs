//! Checks the profile of the recursion on one thread (BENCHMARKS.md). Times are only compared with each
//! other, because they depend on the machine.

use std::num::NonZeroUsize;

use ralps_bench::{time_kernels, time_recursion, uniform};
use ralps_core::{
    sort_block, BlockSettings, CostModel, Fallback, MemoryBudget, SortKey, SortParameters,
};

fn settings(max_depth: usize) -> BlockSettings {
    let parameters = SortParameters {
        grid_intervals: 8,
        small_node_keys: 64,
        chunk_keys: 500,
        max_depth,
    };
    BlockSettings {
        config: parameters.validate().unwrap(),
        model: CostModel {
            workers: NonZeroUsize::new(16).unwrap(),
            ..CostModel::default()
        },
        overdecomposition: NonZeroUsize::MIN,
        tolerance_percent: 10,
        fallback: Some(Fallback {
            sample_keys: 64,
            quantile_bins: 8,
            digit_bits: 3,
        }),
        budget: MemoryBudget::Unlimited,
        detect_presorted: false,
        standard_max_keys: 0,
        sampled_splitters: false,
    }
}

/// Profile the recursion and compare it with the one of the core.
fn check<K: SortKey>(keys: &[K], settings: &BlockSettings) -> [u64; 3] {
    let mut leaves = 0;
    let stats = sort_block(&mut keys.to_vec(), settings, |_| leaves += 1).unwrap();
    let profile = time_recursion(keys, settings).unwrap();
    assert_eq!(profile.splits, stats.splits as u64);
    assert_eq!(profile.leaves, leaves);
    // The parts do not overlap, so their sum is at most the total.
    let parts = profile.bounds_ns
        + profile.count_ns
        + profile.scatter_ns
        + profile.planning_ns
        + profile.leaves_ns;
    assert!(parts <= profile.total_ns, "{profile:?}");
    for time in [profile.bounds_ns, profile.leaves_ns] {
        assert!(time > 0, "{profile:?}");
    }
    let split_times = [profile.count_ns, profile.scatter_ns, profile.planning_ns];
    if profile.splits > 0 {
        assert!(split_times.iter().all(|&time| time > 0), "{profile:?}");
    }
    [profile.splits, profile.count_passes, profile.leaves]
}

#[test]
fn the_profiled_recursion_is_the_recursion_of_the_core() {
    let keys = uniform(0_u64, u64::MAX, 10_000, 42).unwrap();
    let [splits, passes, leaves] = check(&keys, &settings(6));
    assert!(splits > 1 && passes >= splits && leaves > splits);
    let [splits, ..] = check(&keys, &settings(1));
    assert_eq!(splits, 1);
    // Special values, and blocks that are one leaf.
    let floats: Vec<f64> = keys.iter().copied().map(f64::from_bits).collect();
    check(&floats, &settings(6));
    assert_eq!(check(&keys, &settings(0)), [0, 0, 1]);
    assert_eq!(check(&[7_u32; 3_000], &settings(6)), [0, 0, 1]);
    assert_eq!(check::<u64>(&[], &settings(6)), [0, 0, 1]);
}

#[test]
fn the_parts_of_a_split_are_timed() {
    let keys = uniform(0_u64, u64::MAX, 10_000, 42).unwrap();
    let kernels = time_kernels(&keys, &settings(6)).unwrap();
    // One region has at most 2B - 1 cells.
    assert!((8..=15).contains(&kernels.cells));
    let times = [
        kernels.read_ns,
        kernels.search_ns,
        kernels.count_ns,
        kernels.bin_ns,
        kernels.place_ns,
        kernels.scatter_ns,
    ];
    assert!(times.iter().all(|&time| time > 0), "{kernels:?}");
    // A block with one key has one cell, and an empty block has none.
    assert_eq!(time_kernels(&[f32::NAN], &settings(6)).unwrap().cells, 1);
    assert_eq!(time_kernels::<i32>(&[], &settings(6)).unwrap().cells, 0);
}
