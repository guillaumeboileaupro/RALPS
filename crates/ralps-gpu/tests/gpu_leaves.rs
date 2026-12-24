//! Compares the leaves sorted on real Vulkan adapters with `ralps_core::reference_sort` bit for bit (P09.5). These
//! tests need a GPU or llvmpipe, so they are ignored by default: run them with
//! `cargo test -p ralps-gpu --test gpu_leaves -- --ignored --test-threads=1`.

// A list of one leaf is a list of leaves, not a range of values.
#![allow(clippy::single_range_in_vec_init)]

use std::ops::Range;

use ralps_core::{reference_sort, SortKey};
use ralps_gpu::{
    device_sort_leaves, leaf_capacity, open, vulkan_adapters, AdapterKind, AdapterSummary,
    GpuDevice, GpuError, Requirement, LEAVES_PER_DISPATCH,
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

/// The GPU sorts each leaf like the standard library and leaves the other keys alone.
fn assert_matches<K: SortKey>(gpu: &GpuDevice, keys: &[K], leaves: &[Range<usize>]) {
    let mut sorted = keys.to_vec();
    device_sort_leaves(gpu, &mut sorted, leaves).unwrap();
    let mut expected = keys.to_vec();
    for leaf in leaves {
        reference_sort(&mut expected[leaf.clone()]);
    }
    assert!(
        encodings(&sorted) == encodings(&expected),
        "{} keys in {} leaves: the GPU order differs",
        keys.len(),
        leaves.len()
    );
}

/// Leaves of the lengths in `lengths`, one after the other, with a gap of `gap` keys after each.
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

/// Leaves of every length around the powers of two up to the capacity, empty leaves and gaps.
fn assert_type<K: SortKey>(gpu: &GpuDevice, key: impl Fn(u64) -> K) {
    let capacity = leaf_capacity(&gpu.summary);
    let mut lengths = vec![0, 1, 2, 3, 255, 256, 257, 1_000, capacity - 1, capacity];
    lengths.extend(
        bits(40, 3)
            .into_iter()
            .map(|bits| bits as usize % (capacity + 1)),
    );
    let (leaves, count) = leaves_of(&lengths, 5);
    let keys: Vec<K> = bits(count, 1).into_iter().map(&key).collect();
    assert_matches(gpu, &keys, &leaves);
    // Equal keys, and few distinct keys whose order shows in their bits.
    let equal = vec![key(0x8000_0000_0000_0001); capacity];
    assert_matches(gpu, &equal, &[0..capacity]);
    let few: Vec<K> = bits(capacity, 2)
        .into_iter()
        .map(|bits| key(bits & 0x8000_0000_0000_0003))
        .collect();
    assert_matches(gpu, &few, &[0..capacity]);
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
        f64::from_bits(0x7ff8_0000_0000_0001),
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
        f64::from_bits(1),
        -1.5,
        1.5,
    ];
    assert_matches(gpu, &special, &[0..special.len()]);
}

fn assert_errors(gpu: &GpuDevice) {
    let capacity = leaf_capacity(&gpu.summary);
    let keys: Vec<u64> = bits(capacity + 10, 4);
    let mut copy = keys.clone();
    assert_eq!(
        device_sort_leaves(gpu, &mut copy, &[0..capacity + 1]),
        Err(GpuError::LeafTooLarge {
            keys: capacity + 1,
            max_keys: capacity
        })
    );
    assert_eq!(
        device_sort_leaves(gpu, &mut copy, &[0..10, 5..20]),
        Err(GpuError::InvalidLeaves)
    );
    assert_eq!(
        device_sort_leaves(gpu, &mut copy, &[0..capacity + 11]),
        Err(GpuError::InvalidLeaves)
    );
    assert_eq!(copy, keys, "an error must leave the keys unchanged");
    // No leaf, or only leaves of fewer than two keys, changes nothing.
    device_sort_leaves(gpu, &mut copy, &[]).unwrap();
    device_sort_leaves(gpu, &mut copy, &[0..1, 1..1, 7..8]).unwrap();
    assert_eq!(copy, keys);
    device_sort_leaves::<u64>(gpu, &mut [], &[]).unwrap();
}

/// More leaves than one dispatch sorts, and more than one dimension of workgroups holds.
fn assert_many_leaves(gpu: &GpuDevice) {
    let per_dimension = gpu.summary.max_compute_workgroups_per_dimension as usize;
    let lengths: Vec<usize> = (0..LEAVES_PER_DISPATCH * 2 + 1)
        .map(|leaf| 2 + leaf % 31)
        .collect();
    let (leaves, count) = leaves_of(&lengths, 0);
    assert_matches(gpu, &bits(count, 5), &leaves);
    let (leaves, count) = leaves_of(&vec![16; per_dimension + 1], 1);
    assert_matches(gpu, &bits(count, 6), &leaves);
}

#[test]
#[ignore = "needs a GPU"]
fn the_hardware_adapter_sorts_leaves_like_the_processor() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let gpu = open(&adapters, Requirement::Hardware).unwrap();
    assert_every_type(&gpu);
    assert_errors(&gpu);
    assert_many_leaves(&gpu);

    // 16,777,216 u64 keys in full leaves.
    let capacity = leaf_capacity(&gpu.summary);
    let (leaves, count) = leaves_of(&vec![capacity; (1 << 24) / capacity], 0);
    assert_matches(&gpu, &bits(count, 7), &leaves);
}

#[test]
#[ignore = "needs llvmpipe"]
fn the_software_adapter_sorts_leaves_like_the_processor() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let software: Vec<_> = adapters
        .into_iter()
        .filter(|adapter| AdapterSummary::of_adapter(adapter).kind == AdapterKind::Software)
        .collect();
    let gpu = open(&software, Requirement::AnyAdapter).unwrap();
    assert_every_type(&gpu);
    assert_errors(&gpu);
    assert_many_leaves(&gpu);
}
