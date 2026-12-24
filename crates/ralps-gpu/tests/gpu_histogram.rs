//! Compares the bounds and the histogram computed on real Vulkan adapters with `Bounds::of` and `Histogram::count`
//! (P09.3). These tests need a GPU or llvmpipe, so they are ignored by default: run them with
//! `cargo test -p ralps-gpu --test gpu_histogram -- --ignored --test-threads=1`.

use ralps_core::{BlockGrid, Bounds, Histogram, Region, SortConfig, SortKey, SortParameters};
use ralps_gpu::{
    device_bounds, device_histogram, open, vulkan_adapters, AdapterKind, AdapterSummary, GpuDevice,
    GpuError, Requirement,
};

fn config() -> SortConfig {
    SortParameters {
        grid_intervals: 64,
        small_node_keys: 64,
        chunk_keys: 4_096,
        max_depth: 4,
    }
    .validate()
    .unwrap()
}

/// 64 random bits per key, from a linear congruential sequence.
fn bits(count: usize, seed: u64) -> Vec<u64> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            state ^ (state >> 29)
        })
        .collect()
}

fn same_bounds<K: SortKey>(left: &Bounds<K>, right: &Bounds<K>) -> bool {
    let range = |bounds: &Bounds<K>, region| {
        bounds
            .region(region)
            .map(|range| (range.min().key_bits(), range.max().key_bits()))
    };
    Region::ALL
        .into_iter()
        .all(|region| range(left, region) == range(right, region))
}

/// The GPU gives the bounds and the counts of the processor on `keys`.
fn assert_matches<K: SortKey>(gpu: &GpuDevice, keys: &[K]) {
    let bounds = device_bounds(gpu, keys).unwrap();
    let expected = Bounds::of(keys);
    assert!(
        same_bounds(&bounds, &expected),
        "{} keys: {bounds:?} != {expected:?}",
        keys.len()
    );
    let grid = BlockGrid::union(&expected, &config());
    let counts = device_histogram(gpu, &grid, keys).unwrap();
    let histogram = Histogram::count(&grid, keys).unwrap();
    assert_eq!(counts, histogram.counts(), "{} keys", keys.len());
}

/// Random keys of every region, sizes around the workgroups, equal keys and one key.
fn assert_type<K: SortKey>(gpu: &GpuDevice, key: impl Fn(u64) -> K) {
    for (count, seed) in [(1, 1), (127, 2), (128, 3), (129, 4), (257, 5), (100_003, 6)] {
        let keys: Vec<K> = bits(count, seed).into_iter().map(&key).collect();
        assert_matches(gpu, &keys);
    }
    let equal = vec![key(0x8000_0000_0000_0001); 1_000];
    assert_matches(gpu, &equal);
    assert_matches::<K>(gpu, &[]);
}

fn assert_every_type(gpu: &GpuDevice) {
    assert_type(gpu, |bits| bits);
    assert_type(gpu, |bits| bits as u32);
    assert_type(gpu, |bits| bits as i64);
    assert_type(gpu, |bits| bits as i32);
    // Random bits give NaNs, infinities, zeros and subnormals of both signs.
    assert_type(gpu, f64::from_bits);
    assert_type(gpu, |bits| f32::from_bits(bits as u32));
    let special = [
        f64::NAN,
        -f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
        f64::from_bits(1),
        1.5,
    ];
    assert_matches(gpu, &special);

    // A key outside the grid is an error, and the device still works after it.
    let keys = [10_u64, 20, 30];
    let grid = BlockGrid::union(&Bounds::of(&keys[..2]), &config());
    assert_eq!(
        device_histogram(gpu, &grid, &keys),
        Err(GpuError::KeyOutsideBounds)
    );
    let no_cell = BlockGrid::union(&Bounds::<u64>::EMPTY, &config());
    assert_eq!(
        device_histogram(gpu, &no_cell, &keys),
        Err(GpuError::KeyOutsideBounds)
    );
    assert_matches(gpu, &keys);
}

#[test]
#[ignore = "needs a GPU"]
fn the_hardware_adapter_counts_like_the_processor() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let gpu = open(&adapters, Requirement::Hardware).unwrap();
    assert_every_type(&gpu);

    // More workgroups than one dimension allows, for both shaders: two rows of workgroups.
    let per_dimension = gpu.summary.max_compute_workgroups_per_dimension as usize;
    let keys: Vec<u64> = bits(per_dimension * 256 + 1, 7);
    assert_matches(&gpu, &keys);
}

#[test]
#[ignore = "needs llvmpipe"]
fn the_software_adapter_counts_like_the_processor() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let software: Vec<_> = adapters
        .into_iter()
        .filter(|adapter| AdapterSummary::of_adapter(adapter).kind == AdapterKind::Software)
        .collect();
    let gpu = open(&software, Requirement::AnyAdapter).unwrap();
    assert_every_type(&gpu);
}
