//! The timing functions of P10.2 on real Vulkan adapters. These tests need a GPU or llvmpipe, so they are ignored by
//! default: run them with `cargo test --release -p ralps-gpu --test gpu_costs -- --ignored --test-threads=1`.

use std::time::Instant;

use ralps_gpu::{
    device_sort_leaves, leaf_capacity, open, time_download, time_launch, time_pass_dispatch,
    time_upload, vulkan_adapters, AdapterKind, AdapterSummary, GpuDevice, GpuError, LaunchPipeline,
    LinearCost, Requirement,
};

/// Every function measures a positive time, and the transfers of 1 to 32 MiB take longer for more bytes.
fn assert_costs(gpu: &GpuDevice) {
    let launch = LaunchPipeline::new(gpu);
    for _ in 0..3 {
        assert!(time_launch(gpu, &launch).unwrap() > 0);
        assert!(time_pass_dispatch(gpu).unwrap() > 0);
    }
    let sizes = [1_u64 << 20, 4 << 20, 16 << 20, 32 << 20];
    let mut uploads = Vec::new();
    let mut downloads = Vec::new();
    for &bytes in &sizes {
        for _ in 0..3 {
            uploads.push((bytes, time_upload(gpu, bytes).unwrap()));
            // time_download checks the bytes it reads back.
            downloads.push((bytes, time_download(gpu, bytes).unwrap()));
        }
    }
    // The fit refuses a time that does not grow with the size; its fixed part is not checked, because P10.2 found
    // that the time grows faster than one line between these sizes.
    let upload = LinearCost::fit(&uploads).unwrap();
    let download = LinearCost::fit(&downloads).unwrap();
    eprintln!(
        "{}: upload {upload:?}, download {download:?}",
        gpu.summary.name
    );
    // Sizes that are not multiples of 8 are rounded up, and an empty transfer still works.
    assert!(time_upload(gpu, 13).unwrap() > 0);
    assert!(time_download(gpu, 0).unwrap() > 0);
    // A size one buffer cannot hold is refused before anything is allocated, even when rounding it would overflow.
    let max_words = (gpu.device.limits().max_buffer_size / 8) as usize;
    for bytes in [u64::MAX, (max_words as u64 + 1) * 8] {
        for timing in [time_upload, time_download] {
            match timing(gpu, bytes) {
                Err(GpuError::TooLarge { keys, max_keys }) => {
                    assert_eq!(max_keys, max_words);
                    assert!(keys > max_keys);
                }
                other => panic!("{bytes} bytes: {other:?}"),
            }
        }
    }
    assert_counters(gpu);
}

/// The counters of a leaf sort: one submission, every key read back, and the timing functions not counted.
fn assert_counters(gpu: &GpuDevice) {
    let capacity = leaf_capacity(&gpu.summary);
    let mut keys: Vec<u64> = (0..10 * capacity as u64).rev().collect();
    let leaves: Vec<_> = (0..10)
        .map(|leaf| leaf * capacity..(leaf + 1) * capacity)
        .collect();
    let before = gpu.counters();
    time_upload(gpu, 1 << 20).unwrap();
    time_download(gpu, 1 << 20).unwrap();
    let launch = LaunchPipeline::new(gpu);
    time_launch(gpu, &launch).unwrap();
    time_pass_dispatch(gpu).unwrap();
    assert_eq!(
        gpu.counters(),
        before,
        "the timing functions are not counted"
    );
    let started = Instant::now();
    device_sort_leaves(gpu, &mut keys, &leaves).unwrap();
    let elapsed = started.elapsed().as_nanos() as u64;
    let counted = gpu.counters().since(before);
    assert!(counted.record_ns > 0 && counted.wait_ns > 0, "{counted:?}");
    assert!(
        counted.record_ns + counted.wait_ns <= elapsed,
        "{counted:?} in {elapsed} ns"
    );
    assert_eq!(counted.submissions, 1);
    assert_eq!(counted.pipelines, 1, "10 leaves fit in one dispatch");
    assert_eq!(counted.downloaded_bytes, keys.len() as u64 * 8);
    // The keys, the table of leaves (16 bytes at least) and the uniform of the dispatch (16 bytes).
    assert_eq!(counted.uploaded_bytes, keys.len() as u64 * 8 + 10 * 8 + 16);
    assert!(keys
        .windows(2)
        .take(capacity - 1)
        .all(|pair| pair[0] <= pair[1]));
}

#[test]
#[ignore = "needs a GPU"]
fn the_hardware_adapter_times_transfers_and_launches() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let gpu = open(&adapters, Requirement::Hardware).unwrap();
    assert_costs(&gpu);
}

#[test]
#[ignore = "needs llvmpipe"]
fn the_software_adapter_times_transfers_and_launches() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let software: Vec<_> = adapters
        .into_iter()
        .filter(|adapter| AdapterSummary::of_adapter(adapter).kind == AdapterKind::Software)
        .collect();
    let gpu = open(&software, Requirement::AnyAdapter).unwrap();
    assert_costs(&gpu);
}
