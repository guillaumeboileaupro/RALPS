//! Runs u64 arithmetic on real Vulkan adapters (P09.2). These tests need a GPU or llvmpipe, so they are ignored by
//! default: run them with `cargo test -p ralps-gpu --test gpu_device -- --ignored --test-threads=1`.

use ralps_gpu::{
    add_one, check_int64, open, vulkan_adapters, AdapterError, AdapterKind, AdapterSummary,
    GpuDevice, Requirement, CHECK_KEYS,
};

/// Keys of every magnitude, from a 64-bit linear congruential sequence.
fn keys(count: usize) -> Vec<u64> {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            state >> (state % 64)
        })
        .collect()
}

fn assert_computes_with_u64(gpu: &GpuDevice) {
    check_int64(gpu).unwrap();
    assert_eq!(add_one(gpu, &[]).unwrap(), Vec::<u64>::new());
    // One partial workgroup, and several workgroups whose last is partial.
    for count in [1, 63, 64, 65, 100_003] {
        let input = keys(count);
        let expected: Vec<u64> = input.iter().map(|key| key.wrapping_add(1)).collect();
        assert_eq!(add_one(gpu, &input).unwrap(), expected, "{count} keys");
    }
    let wrapped = add_one(gpu, &CHECK_KEYS).unwrap();
    assert_eq!(wrapped[2], 1 << 32);
    assert_eq!(wrapped[5], 0);

    // One key more than one dispatch allows is an error, not a panic, and the device still works after it.
    let summary = &gpu.summary;
    let max_keys = (summary.max_compute_workgroups_per_dimension as usize * 64)
        .min((summary.max_storage_buffer_binding_size / 8) as usize)
        .min((summary.max_buffer_size / 8) as usize);
    let error = add_one(gpu, &vec![0; max_keys + 1]).unwrap_err();
    assert!(matches!(error, AdapterError::TooLarge { .. }), "{error}");
    check_int64(gpu).unwrap();
}

#[test]
#[ignore = "needs a GPU"]
fn the_hardware_adapter_computes_with_u64() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let gpu = open(&adapters, Requirement::Hardware).unwrap();
    assert!(gpu.summary.kind.is_hardware(), "{:?}", gpu.summary);
    assert_computes_with_u64(&gpu);
}

#[test]
#[ignore = "needs llvmpipe"]
fn the_software_adapter_computes_with_u64() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let software: Vec<_> = adapters
        .into_iter()
        .filter(|adapter| AdapterSummary::of_adapter(adapter).kind == AdapterKind::Software)
        .collect();
    let gpu = open(&software, Requirement::AnyAdapter).unwrap();
    assert_eq!(gpu.summary.kind, AdapterKind::Software);
    assert_computes_with_u64(&gpu);
}
