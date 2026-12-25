//! The device memory plan of P10.3 against the allocator of real Vulkan adapters. These tests need a GPU or
//! llvmpipe, so they are ignored by default: run them with
//! `cargo test --release -p ralps-gpu --test gpu_memory -- --ignored --test-threads=1`.

use ralps_core::{SortConfig, SortKey, SortParameters};
use ralps_gpu::{
    device_sort, open, vulkan_adapters, AdapterKind, AdapterSummary, DeviceMemoryPlan, GpuDevice,
    Requirement,
};

/// An integrated GPU takes its buffers from main memory: keep a reserve, as `gpu_sort` does.
const MIN_AVAILABLE_BYTES: u64 = 3 << 30;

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

fn config() -> SortConfig {
    SortParameters::default().validate().unwrap()
}

/// Bits of a linear congruential sequence.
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

/// Sort `keys` and check that the bytes allocated on the device stayed within the plan. Returns the share of the
/// plan that was used.
fn assert_within_plan<K: SortKey>(gpu: &GpuDevice, keys: &[K], name: &str) -> f64 {
    let plan = DeviceMemoryPlan::new(keys.len(), &config(), &gpu.summary).unwrap();
    let before = gpu
        .allocated_device_bytes()
        .expect("Vulkan gives an allocator report");
    gpu.reset_peak_device_bytes();
    let mut sorted = keys.to_vec();
    device_sort(gpu, &mut sorted, &config()).unwrap();
    let after = gpu.allocated_device_bytes().unwrap();
    // wgpu may free a buffer of an earlier test during the sort, so the bytes used are counted from the lower of the
    // two, which can only overstate them.
    let used = gpu.peak_device_bytes().unwrap() - before.min(after);
    let mut expected: Vec<u64> = keys.iter().map(|key| key.to_ordered()).collect();
    expected.sort_unstable();
    let encodings: Vec<u64> = sorted.iter().map(|key| key.to_ordered()).collect();
    assert!(encodings == expected, "{name}: not sorted");
    assert!(
        used <= plan.device_bytes(),
        "{name}: {used} bytes used, {} planned",
        plan.device_bytes()
    );
    assert!(
        after <= before,
        "{name}: {} bytes left on the device",
        after - before
    );
    let share = used as f64 / plan.device_bytes() as f64;
    eprintln!(
        "{}: {name}: {} keys, {used} of {} planned bytes ({:.0} %), {:.1} bytes per key",
        gpu.summary.name,
        keys.len(),
        plan.device_bytes(),
        100.0 * share,
        used as f64 / keys.len() as f64
    );
    share
}

fn assert_inputs(gpu: &GpuDevice, large: usize) {
    for count in [5_000, large / 10, large] {
        let uniform = bits(count, 7);
        let share = assert_within_plan(gpu, &uniform, "uniform u64");
        if count == large {
            // The bound is not loose for the input that splits most evenly.
            assert!(
                share > 0.5,
                "the plan is more than twice what uniform keys use"
            );
        }
        let clustered: Vec<u64> = uniform.iter().map(|bits| 1 << 40 | (bits & 0xff)).collect();
        assert_within_plan(gpu, &clustered, "256 adjacent u64");
        let floats: Vec<f64> = uniform
            .iter()
            .enumerate()
            .map(|(index, &bits)| match index % 5 {
                0 => f64::from_bits(0x7ff8_0000_0000_0000 | (bits & 0xff)),
                1 => -((bits >> 11) as f64),
                _ => (bits >> 11) as f64 / 3.0,
            })
            .collect();
        assert_within_plan(gpu, &floats, "f64 with NaN payloads");
        let small: Vec<i32> = uniform
            .iter()
            .map(|&bits| (bits % 1_000) as i32 - 500)
            .collect();
        assert_within_plan(gpu, &small, "i32 in -500..500");
        assert_within_plan(gpu, &vec![3.5_f32; count], "constant f32");
    }
}

#[test]
#[ignore = "needs a GPU"]
fn the_hardware_adapter_stays_within_the_plan() {
    assert_memory_available();
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let gpu = open(&adapters, Requirement::Hardware).unwrap();
    assert_inputs(&gpu, 1_000_003);
}

#[test]
#[ignore = "needs llvmpipe"]
fn the_software_adapter_stays_within_the_plan() {
    assert_memory_available();
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let software: Vec<_> = adapters
        .into_iter()
        .filter(|adapter| AdapterSummary::of_adapter(adapter).kind == AdapterKind::Software)
        .collect();
    let gpu = open(&software, Requirement::AnyAdapter).unwrap();
    assert_inputs(&gpu, 200_003);
}
