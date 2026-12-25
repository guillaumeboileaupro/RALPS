//! The device memory plan of P10.3, on adapters described by hand: no GPU is needed.

use ralps_core::{max_union_cells, SortConfig, SortParameters};
use ralps_gpu::{
    AdapterKind, AdapterSummary, DeviceMemoryPlan, GpuError, FALLBACK_DIGIT_BITS, SCATTER_TILE,
};

fn adapter(binding: u64) -> AdapterSummary {
    AdapterSummary {
        name: "gpu".to_string(),
        kind: AdapterKind::Integrated,
        driver: String::new(),
        driver_info: String::new(),
        shader_int64: true,
        max_storage_buffer_binding_size: binding,
        max_buffer_size: binding,
        max_compute_workgroup_storage_size: 65_536,
        max_compute_invocations_per_workgroup: 256,
        max_compute_workgroups_per_dimension: 65_535,
    }
}

fn config() -> SortConfig {
    SortParameters::default().validate().unwrap()
}

#[test]
fn the_plan_counts_every_key_buffer_and_grows_with_the_keys() {
    let adapter = adapter(1 << 40);
    let config = config();
    let cells = max_union_cells(&config).unwrap() as u64;
    let bins = cells.min(4_096);
    let mut previous = 0;
    for keys in [0_usize, 1, 2, 4_097, 100_000, 1_000_000, 16_777_216] {
        let plan = DeviceMemoryPlan::new(keys, &config, &adapter).unwrap();
        assert_eq!(plan.keys(), keys);
        let n = keys as u64;
        // The scatter of a node of every key: the keys, two u32 per key and the output, each written with a staging
        // copy, the output read back, and the counts of every bin in every tile, written with a staging copy.
        let tiles = n.div_ceil(SCATTER_TILE as u64);
        let counts = bins * tiles;
        // Also the first level of the scan of the counts, and 128 bytes of slack for each of the 15 buffers of the
        // scatter at least.
        // The grid adds one u64 boundary and one u32 bin per cell, each with a staging copy.
        let grid = 24 * cells;
        let floor = 56 * n + 16 * counts + 16 * counts.div_ceil(256) + grid + 15 * 128;
        assert!(
            plan.device_bytes() >= floor,
            "{keys}: {plan:?} below {floor}"
        );
        // And not much more: the grid, the slack of each buffer, and the other levels of the scan.
        let rest = 512 * 1024 + 16 * tiles + counts / 8;
        assert!(plan.device_bytes() <= floor + rest, "{keys}: {plan:?}");
        assert!(plan.device_bytes() >= previous, "{keys}: {plan:?} shrinks");
        previous = plan.device_bytes();
        assert!(plan.largest_buffer_bytes() >= (8 * n).max(16));
    }
}

#[test]
fn keys_or_counts_beyond_one_binding_are_too_large() {
    let config = config();
    // 128 MiB, as llvmpipe: 16 Mi keys fit in one buffer.
    let llvmpipe = adapter(128 << 20);
    let keys_limit: usize = 16 << 20;
    match DeviceMemoryPlan::new(keys_limit + 1, &config, &llvmpipe) {
        Err(GpuError::TooLarge { keys, max_keys }) => {
            assert_eq!((keys, max_keys), (keys_limit + 1, keys_limit));
        }
        other => panic!("{other:?}"),
    }
    // 12 Mi keys fit, but 8 bytes for each of the bins of every tile do not.
    let bins = max_union_cells(&config).unwrap().min(4_096);
    let keys: usize = 12 << 20;
    assert!(8 * bins * keys.div_ceil(SCATTER_TILE) > 128 << 20);
    assert!(matches!(
        DeviceMemoryPlan::new(keys, &config, &llvmpipe),
        Err(GpuError::TooLarge { .. })
    ));
    // A few keys, but a grid whose boundaries alone exceed one binding: 7 * (2 * 20,000,000 - 1) cells of 8 bytes.
    let wide = SortParameters {
        grid_intervals: 20_000_000,
        small_node_keys: 20_000_000,
        chunk_keys: 20_000_000,
        ..SortParameters::default()
    }
    .validate()
    .unwrap();
    assert!(8 * max_union_cells(&wide).unwrap() > 128 << 20);
    assert!(matches!(
        DeviceMemoryPlan::new(5_000, &wide, &llvmpipe),
        Err(GpuError::TooLarge { .. })
    ));
    let roomy = adapter(1 << 40);
    let plan = DeviceMemoryPlan::new(5_000, &wide, &roomy).unwrap();
    assert!(plan.largest_buffer_bytes() >= 8 * max_union_cells(&wide).unwrap() as u64);
    // Far beyond any size: an error, not an overflow.
    let huge = adapter(u64::MAX);
    assert!(matches!(
        DeviceMemoryPlan::new(usize::MAX, &config, &huge),
        Err(GpuError::TooLarge { .. })
    ));
}

#[test]
fn the_check_refuses_fewer_bytes_than_the_plan() {
    let plan = DeviceMemoryPlan::new(1_000_000, &config(), &adapter(1 << 30)).unwrap();
    let needed = plan.device_bytes();
    assert_eq!(plan.check(needed), Ok(()));
    assert_eq!(plan.check(u64::MAX), Ok(()));
    assert_eq!(
        plan.check(needed - 1),
        Err(GpuError::OutOfMemory {
            needed,
            available: needed - 1
        })
    );
    assert_eq!(
        plan.check(0).unwrap_err().to_string(),
        format!("the sort needs {needed} bytes of device memory, 0 are available")
    );
}

#[test]
fn an_empty_sort_still_counts_its_smallest_buffers() {
    // Every buffer has at least 16 bytes, written with a staging copy, and 128 bytes of slack.
    let plan = DeviceMemoryPlan::new(0, &config(), &adapter(1 << 30)).unwrap();
    assert!(plan.device_bytes() >= 15 * (2 * 16 + 128), "{plan:?}");
}

#[test]
fn a_grid_of_few_cells_still_plans_for_the_radix_cells() {
    // Two intervals give 7 * 3 union cells, fewer than the cells of the radix digit that replaces a grid that does
    // not split a node.
    let parameters = SortParameters {
        grid_intervals: 2,
        ..SortParameters::default()
    };
    let config = parameters.validate().unwrap();
    assert!(max_union_cells(&config).unwrap() < 1 << FALLBACK_DIGIT_BITS);
    let keys: u64 = 1_000_000;
    let plan = DeviceMemoryPlan::new(keys as usize, &config, &adapter(1 << 30)).unwrap();
    let radix_cells = (1 << FALLBACK_DIGIT_BITS) + 1;
    let counts = radix_cells * keys.div_ceil(SCATTER_TILE as u64);
    assert!(plan.device_bytes() >= 56 * keys + 16 * counts, "{plan:?}");
}
