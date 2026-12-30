//! Checks the global leaves of P13.4 on a real Vulkan adapter: a node above the leaf capacity and of at most
//! `global_leaf_keys` keys is sorted in global memory, bit for bit like `ralps_core::reference_sort`. These tests need
//! a GPU, so they are ignored by default: run them with
//! `cargo test --release -p ralps-gpu --test gpu_global_leaves -- --ignored --test-threads=1 --nocapture`.

use ralps_core::{reference_sort, SortConfig, SortKey, SortParameters};
use ralps_gpu::{
    device_sort, device_sort_with, leaf_capacity, open, vulkan_adapters, DeviceSortOptions,
    DeviceSortStats, GpuDevice, Requirement,
};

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

fn config() -> SortConfig {
    SortParameters::default().validate().unwrap()
}

fn encodings<K: SortKey>(keys: &[K]) -> Vec<u64> {
    keys.iter().map(|key| key.to_ordered()).collect()
}

/// Sort with `global_leaf_keys`, check the bits and return the statistics and the submissions.
fn sort<K: SortKey>(
    gpu: &GpuDevice,
    keys: &[K],
    global_leaf_keys: usize,
) -> (DeviceSortStats, u64) {
    let mut sorted = keys.to_vec();
    let before = gpu.counters().submissions;
    let options = DeviceSortOptions { global_leaf_keys };
    let stats = device_sort_with(gpu, &mut sorted, &config(), &options).unwrap();
    let submissions = gpu.counters().submissions - before;
    let mut expected = keys.to_vec();
    reference_sort(&mut expected);
    assert!(
        encodings(&sorted) == encodings(&expected),
        "{} keys, {global_leaf_keys}",
        keys.len()
    );
    (stats, submissions)
}

fn gpu() -> GpuDevice {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    open(&adapters, Requirement::Hardware).unwrap()
}

#[test]
#[ignore = "needs a GPU"]
fn a_block_slightly_above_a_leaf_is_one_global_leaf() {
    let gpu = gpu();
    let capacity = leaf_capacity(&gpu.summary);
    let limit = 4 * capacity;
    for (seed, count) in [
        capacity + 1,
        2 * capacity - 1,
        2 * capacity,
        3 * capacity + 7,
        limit,
    ]
    .into_iter()
    .enumerate()
    {
        let keys = bits(count, seed as u64);
        let (stats, submissions) = sort(&gpu, &keys, limit);
        assert_eq!(
            (stats.nodes, stats.global_leaves, stats.leaves),
            (0, 1, 0),
            "{count}"
        );
        assert_eq!(submissions, 1, "{count}");
        // Random bits give NaNs, infinities, zeros and subnormals of both signs.
        let floats: Vec<f64> = keys.iter().map(|&bits| f64::from_bits(bits)).collect();
        sort(&gpu, &floats, limit);
        let signed: Vec<i32> = keys.iter().map(|&bits| bits as i32).collect();
        sort(&gpu, &signed, limit);
        let repeated: Vec<u32> = keys.iter().map(|&bits| (bits % 5) as u32).collect();
        sort(&gpu, &repeated, limit);
    }
}

#[test]
#[ignore = "needs a GPU"]
fn the_limit_decides_between_a_global_leaf_and_a_split() {
    let gpu = gpu();
    let capacity = leaf_capacity(&gpu.summary);
    let keys = bits(3 * capacity, 5);
    let (at, _) = sort(&gpu, &keys, keys.len());
    assert_eq!((at.nodes, at.global_leaves), (0, 1));
    let (below, _) = sort(&gpu, &keys, keys.len() - 1);
    assert_eq!(below.global_leaves, 0);
    assert!(below.nodes >= 1);
    // At or below the capacity, including 0, the option changes nothing.
    let mut plain = keys.clone();
    let expected = device_sort(&gpu, &mut plain, &config()).unwrap();
    for limit in [0, capacity] {
        assert_eq!(sort(&gpu, &keys, limit).0, expected);
    }
}

#[test]
#[ignore = "needs a GPU"]
fn the_cells_of_a_large_block_are_global_leaves() {
    let gpu = gpu();
    let capacity = leaf_capacity(&gpu.summary);
    // Some cells of the union grid exceed the leaf capacity at this size (P10.5).
    let keys = bits(1 << 20, 9);
    let (split, split_submissions) = sort(&gpu, &keys, 0);
    let (global, global_submissions) = sort(&gpu, &keys, 4 * capacity);
    eprintln!("split: {split:?}, {split_submissions} submissions");
    eprintln!("global: {global:?}, {global_submissions} submissions");
    assert!(split.nodes > 1);
    assert_eq!(global.nodes, 1);
    assert!(global.global_leaves >= 1);
    assert!(global_submissions < split_submissions);
}

#[test]
#[ignore = "needs a GPU"]
fn global_leaves_stay_within_the_memory_plan() {
    let gpu = gpu();
    let capacity = leaf_capacity(&gpu.summary);
    for keys in [bits(3 * capacity + 7, 3), bits(1 << 20, 9)] {
        let plan = ralps_gpu::DeviceMemoryPlan::new(keys.len(), &config(), &gpu.summary).unwrap();
        let before = gpu
            .allocated_device_bytes()
            .expect("Vulkan gives an allocator report");
        gpu.reset_peak_device_bytes();
        let (stats, _) = sort(&gpu, &keys, 4 * capacity);
        assert!(stats.global_leaves >= 1);
        let after = gpu.allocated_device_bytes().unwrap();
        // As in gpu_memory: counted from the lower of the two, which can only overstate the bytes used.
        let used = gpu.peak_device_bytes().unwrap() - before.min(after);
        assert!(
            used <= plan.device_bytes(),
            "{used} bytes used, {} planned",
            plan.device_bytes()
        );
    }
}
