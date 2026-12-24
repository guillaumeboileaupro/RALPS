//! Keys kept on real Vulkan adapters between passes (P10.1): the leaves equal `reference_sort` bit for bit, and only
//! the stale keys are transferred. These tests need a GPU or llvmpipe, so they are ignored by default: run them with
//! `cargo test --release -p ralps-gpu --test gpu_resident -- --ignored --test-threads=1`.

// A list of one leaf is a list of leaves, not a range of values.
#![allow(clippy::single_range_in_vec_init)]

use std::ops::Range;

use ralps_core::{reference_sort, SortKey};
use ralps_gpu::{
    leaf_capacity, open, vulkan_adapters, AdapterKind, AdapterSummary, DeviceKeys, GpuDevice,
    GpuError, Requirement, Side, Transfers,
};

/// 64 random bits per value, from a linear congruential sequence.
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

/// The ordered encoding is a bijection of the bits, so equal encodings are equal bits.
fn encodings<K: SortKey>(keys: &[K]) -> Vec<u64> {
    keys.iter().map(|key| key.to_ordered()).collect()
}

/// Leaves of the lengths in `lengths`, with a gap of `gap` keys after each.
fn leaves_of(lengths: &[usize], gap: usize) -> (Vec<Range<usize>>, usize) {
    let mut start = 0;
    let leaves = lengths
        .iter()
        .map(|&length| {
            let leaf = start..start + length;
            start += length + gap;
            leaf
        })
        .collect();
    (leaves, start)
}

fn sorted_leaves<K: SortKey>(keys: &[K], leaves: &[Range<usize>]) -> Vec<K> {
    let mut expected = keys.to_vec();
    for leaf in leaves {
        reference_sort(&mut expected[leaf.clone()]);
    }
    expected
}

/// One pass on resident keys: only the keys of the leaves go to the device and come back.
fn assert_leaves<K: SortKey>(gpu: &GpuDevice, key: impl Fn(u64) -> K) {
    let capacity = leaf_capacity(&gpu.summary);
    let lengths = [0, 1, 2, 3, 300, capacity - 1, capacity, 17];
    let (leaves, count) = leaves_of(&lengths, 4);
    let keys: Vec<K> = bits(count, 1).into_iter().map(&key).collect();
    let moved: u64 = leaves
        .iter()
        .filter(|leaf| leaf.len() > 1)
        .map(|leaf| leaf.len() as u64 * 8)
        .sum();
    let mut resident = DeviceKeys::new(gpu, keys.clone()).unwrap();
    resident.sort_leaves(&leaves).unwrap();
    let after_sort = resident.transfers();
    assert_eq!(after_sort.uploaded_bytes, moved);
    assert_eq!(
        after_sort.uploads, 6,
        "one write per leaf of two keys or more"
    );
    assert_eq!(after_sort.downloaded_bytes, 0);
    assert_eq!(after_sort.passes, 1);
    // A second pass finds the leaves current on the device.
    resident.sort_leaves(&leaves).unwrap();
    assert_eq!(resident.transfers().uploaded_bytes, moved);
    assert_eq!(resident.transfers().passes, 2);
    let sorted = resident.into_keys().unwrap();
    assert!(
        encodings(&sorted) == encodings(&sorted_leaves(&keys, &leaves)),
        "the GPU order differs"
    );
}

/// A write on the host makes only its range stale on the device.
fn assert_host_writes(gpu: &GpuDevice) {
    let keys: Vec<u64> = bits(10_000, 2);
    let mut resident = DeviceKeys::new(gpu, keys.clone()).unwrap();
    resident.to_device(0..10_000).unwrap();
    assert_eq!(resident.transfers().uploaded_bytes, 80_000);
    resident.sort_leaves(&[0..1_000, 2_000..3_000]).unwrap();
    assert_eq!(
        resident.transfers().uploaded_bytes,
        80_000,
        "the leaves were already current"
    );
    // Reading keys outside the leaves needs no transfer; reading a leaf reads back that leaf only.
    assert_eq!(resident.host(5_000..6_000).unwrap(), &keys[5_000..6_000]);
    assert_eq!(resident.transfers().downloaded_bytes, 0);
    resident.host(0..500).unwrap();
    assert_eq!(resident.transfers().downloaded_bytes, 4_000);
    assert_eq!(
        resident.residency().stale(Side::Host, 0..10_000),
        Ok(vec![500..1_000, 2_000..3_000])
    );
    // Reverse half of a sorted leaf on the host, then sort it again: 500 keys are uploaded.
    resident.host_mut(2_000..2_500).unwrap().reverse();
    assert_eq!(resident.transfers().downloaded_bytes, 8_000);
    resident.sort_leaves(&[2_000..3_000]).unwrap();
    assert_eq!(resident.transfers().uploaded_bytes, 84_000);
    let expected = sorted_leaves(&keys, &[0..1_000, 2_000..3_000]);
    // The stale keys are 500..1_000 and 2_000..3_000: 1,500 keys in one submission.
    resident.to_host(0..10_000).unwrap();
    let transfers = resident.transfers();
    assert_eq!(transfers.downloaded_bytes, 8_000 + 12_000);
    assert_eq!(transfers.readbacks, 3);
    assert_eq!(resident.into_keys().unwrap(), expected);
}

fn assert_errors(gpu: &GpuDevice) {
    let keys: Vec<u64> = bits(100, 3);
    let mut resident = DeviceKeys::new(gpu, keys.clone()).unwrap();
    let before = resident.residency().clone();
    assert_eq!(
        resident.sort_leaves(&[0..10, 5..20]),
        Err(GpuError::InvalidLeaves)
    );
    assert!(matches!(
        resident.to_device(90..101),
        Err(GpuError::Check(_))
    ));
    assert!(matches!(resident.host(0..101), Err(GpuError::Check(_))));
    assert_eq!(resident.residency(), &before);
    assert_eq!(resident.transfers(), Transfers::default());
    assert_eq!(resident.into_keys().unwrap(), keys);
    let empty = DeviceKeys::<u64>::new(gpu, Vec::new()).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.into_keys().unwrap(), Vec::<u64>::new());
}

fn assert_all(gpu: &GpuDevice) {
    assert_leaves(gpu, |bits| bits);
    assert_leaves(gpu, |bits| bits as i32);
    assert_leaves(gpu, f64::from_bits);
    assert_leaves(gpu, |bits| f32::from_bits(bits as u32));
    assert_host_writes(gpu);
    assert_errors(gpu);
}

#[test]
#[ignore = "needs a GPU"]
fn the_hardware_adapter_keeps_keys_between_passes() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let gpu = open(&adapters, Requirement::Hardware).unwrap();
    assert_all(&gpu);
}

#[test]
#[ignore = "needs llvmpipe"]
fn the_software_adapter_keeps_keys_between_passes() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let software: Vec<_> = adapters
        .into_iter()
        .filter(|adapter| AdapterSummary::of_adapter(adapter).kind == AdapterKind::Software)
        .collect();
    let gpu = open(&software, Requirement::AnyAdapter).unwrap();
    assert_all(&gpu);
}
