//! Compares the sort of a block on real Vulkan adapters with `ralps_core::reference_sort` bit for bit (P09.6). These
//! tests need a GPU or llvmpipe, so they are ignored by default: run them with
//! `cargo test --release -p ralps-gpu --test gpu_sort -- --ignored --test-threads=1 --nocapture`.

use ralps_core::{reference_sort, SortConfig, SortKey, SortParameters};
use ralps_gpu::{
    device_sort, leaf_capacity, open, vulkan_adapters, AdapterKind, AdapterSummary,
    DeviceSortStats, GpuDevice, GpuError, Requirement,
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

/// Smallest memory available before a run. On an integrated GPU the buffers of the device take main memory too,
/// and a run on 16,777,216 keys with about 2 GiB available ended in the OOM killer closing other programs.
const MIN_AVAILABLE_BYTES: u64 = 3 << 30;

/// Stop the test, as NOT RUN, when the system has less than [`MIN_AVAILABLE_BYTES`] available.
fn assert_memory_available() {
    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap();
    let kib: u64 = meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemAvailable:"))
        .and_then(|rest| rest.trim().trim_end_matches("kB").trim().parse().ok())
        .unwrap();
    assert!(
        kib * 1024 >= MIN_AVAILABLE_BYTES,
        "NOT RUN: {} MiB available, at least {} MiB needed",
        kib / 1024,
        MIN_AVAILABLE_BYTES >> 20
    );
}

/// The default configuration: 256 intervals per grid.
fn config() -> SortConfig {
    SortParameters::default().validate().unwrap()
}

/// The ordered encoding is a bijection of the bits, so equal encodings are equal bits.
fn encodings<K: SortKey>(keys: &[K]) -> Vec<u64> {
    keys.iter().map(|key| key.to_ordered()).collect()
}

/// The GPU sort equals the standard library sort bit for bit.
fn assert_sorts<K: SortKey>(gpu: &GpuDevice, keys: &[K], name: &str) -> DeviceSortStats {
    let mut sorted = keys.to_vec();
    let stats = device_sort(gpu, &mut sorted, &config()).unwrap();
    let mut expected = keys.to_vec();
    reference_sort(&mut expected);
    assert!(
        encodings(&sorted) == encodings(&expected),
        "{name}, {} keys: the GPU order differs",
        keys.len()
    );
    eprintln!("{name}: {} keys, {stats:?}", keys.len());
    stats
}

/// Random keys around the leaf capacity and the size of a block, sorted and reversed, equal and two values.
fn assert_type<K: SortKey>(gpu: &GpuDevice, name: &str, key: impl Fn(u64) -> K, large: usize) {
    let capacity = leaf_capacity(&gpu.summary);
    for (seed, count) in [0, 1, 2, capacity, capacity + 1, 3 * capacity + 7, large]
        .into_iter()
        .enumerate()
    {
        let keys: Vec<K> = bits(count, seed as u64).into_iter().map(&key).collect();
        assert_sorts(gpu, &keys, name);
    }
    let mut keys: Vec<K> = bits(large, 11).into_iter().map(&key).collect();
    reference_sort(&mut keys);
    assert_sorts(gpu, &keys, &format!("{name} sorted"));
    keys.reverse();
    assert_sorts(gpu, &keys, &format!("{name} reversed"));
    let equal = vec![key(0x8000_0000_0000_0001); large];
    let stats = assert_sorts(gpu, &equal, &format!("{name} equal"));
    assert_eq!(stats.equal_nodes, 1);
    let two: Vec<K> = bits(large, 12)
        .into_iter()
        .map(|bits| key(bits & 1))
        .collect();
    assert_sorts(gpu, &two, &format!("{name} two values"));
}

/// Distributions that the union grid cannot split, or splits badly.
fn assert_hard_cases(gpu: &GpuDevice, large: usize) {
    // Consecutive integers far from zero.
    let cluster: Vec<u64> = bits(large, 13)
        .into_iter()
        .map(|bits| (1 << 62) + bits % 1_000)
        .collect();
    assert_sorts(gpu, &cluster, "u64 cluster");
    // Floats in a narrow range of a large magnitude, with both zeros, NaNs and infinities around them.
    let mut floats: Vec<f64> = bits(large, 14)
        .into_iter()
        .map(|bits| 1.0e300 + (bits % 4_096) as f64 * 1.0e284)
        .collect();
    floats.extend([
        0.0,
        -0.0,
        f64::NAN,
        -f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ]);
    assert_sorts(gpu, &floats, "f64 cluster");
    // NaNs whose payload is the only difference, then subnormals.
    let nans: Vec<f64> = bits(large, 15)
        .into_iter()
        .map(|bits| f64::from_bits(0x7ff8_0000_0000_0000 | (bits & 0xfff)))
        .collect();
    let stats = assert_sorts(gpu, &nans, "f64 NaN payloads");
    // The union grid has one cell for the NaNs, so the radix cells must split them.
    assert!(stats.radix_nodes > 0, "{stats:?}");
    let subnormals: Vec<f32> = bits(large, 16)
        .into_iter()
        .map(|bits| f32::from_bits((bits as u32) & 0x807f_ffff))
        .collect();
    assert_sorts(gpu, &subnormals, "f32 subnormals");
    // Two adjacent encodings, which no grid splits, alone and as a child of a larger block; the log-uniform input of
    // P09.7 has such children and stopped the sort before they were handled.
    let adjacent: Vec<u64> = bits(large, 20)
        .into_iter()
        .map(|bits| 7 + (bits & 1))
        .collect();
    let stats = assert_sorts(gpu, &adjacent, "u64 adjacent");
    assert_eq!(stats.adjacent_nodes, 1, "{stats:?}");
    let mut mixed: Vec<u64> = bits(large, 21)
        .into_iter()
        .map(|bits| {
            if bits % 3 == 0 {
                bits
            } else {
                1_000 + (bits & 1)
            }
        })
        .collect();
    mixed.push(u64::MAX);
    let stats = assert_sorts(gpu, &mixed, "u64 adjacent child");
    assert!(stats.adjacent_nodes > 0, "{stats:?}");
    let next = f64::from_bits(1.0_f64.to_bits() + 1);
    let floats: Vec<f64> = bits(large, 22)
        .into_iter()
        .map(|bits| if bits & 1 == 0 { 1.0 } else { next })
        .collect();
    assert_sorts(gpu, &floats, "f64 adjacent");
    let signed: Vec<i64> = bits(large, 23)
        .into_iter()
        .map(|bits| -5 + (bits & 1) as i64)
        .collect();
    assert_sorts(gpu, &signed, "i64 adjacent");
    let three: Vec<u32> = bits(large, 24)
        .into_iter()
        .map(|bits| 7 + (bits % 3) as u32)
        .collect();
    assert_sorts(gpu, &three, "u32 three consecutive");
    // A few heavy keys among random keys.
    let heavy: Vec<i64> = bits(large, 17)
        .into_iter()
        .map(|bits| {
            if bits % 4 == 0 {
                bits as i64
            } else {
                (bits % 3) as i64 - 1
            }
        })
        .collect();
    assert_sorts(gpu, &heavy, "i64 heavy keys");
}

fn assert_every_type(gpu: &GpuDevice, large: usize) {
    assert_type(gpu, "u64", |bits| bits, large);
    assert_type(gpu, "u32", |bits| bits as u32, large);
    assert_type(gpu, "i64", |bits| bits as i64, large);
    assert_type(gpu, "i32", |bits| bits as i32, large);
    // Random bits give NaNs, infinities, zeros and subnormals of both signs.
    assert_type(gpu, "f64", f64::from_bits, large);
    assert_type(gpu, "f32", |bits| f32::from_bits(bits as u32), large);
    assert_hard_cases(gpu, large);
}

#[test]
#[ignore = "needs a GPU"]
fn the_hardware_adapter_sorts_like_the_processor() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let gpu = open(&adapters, Requirement::Hardware).unwrap();
    assert_memory_available();
    assert_every_type(&gpu, 1_000_003);
}

#[test]
#[ignore = "needs llvmpipe"]
fn the_software_adapter_sorts_like_the_processor() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let software: Vec<_> = adapters
        .into_iter()
        .filter(|adapter| AdapterSummary::of_adapter(adapter).kind == AdapterKind::Software)
        .collect();
    let gpu = open(&software, Requirement::AnyAdapter).unwrap();
    assert_memory_available();
    assert_every_type(&gpu, 200_003);

    // Keys beyond one storage binding: an error, and the keys are unchanged.
    let max_keys = (gpu.summary.max_storage_buffer_binding_size / 8) as usize;
    let mut keys: Vec<u64> = (0..max_keys as u64 + 1).rev().collect();
    let result = device_sort(&gpu, &mut keys, &config());
    assert!(
        matches!(result, Err(GpuError::TooLarge { .. })),
        "{result:?}"
    );
    let unchanged = keys.iter().copied().eq((0..max_keys as u64 + 1).rev());
    assert!(unchanged, "an error must leave the keys unchanged");
}
