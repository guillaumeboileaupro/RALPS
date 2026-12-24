//! The checks of the leaf sort before any GPU work, and the capacity of a leaf (P09.5). No GPU is needed.

// A list of one leaf is a list of leaves, not a range of values.
#![allow(clippy::single_range_in_vec_init)]

use ralps_gpu::{check_leaves, leaf_capacity, AdapterKind, AdapterSummary, GpuError};

fn adapter(shared_bytes: u32) -> AdapterSummary {
    AdapterSummary {
        name: "gpu".to_string(),
        kind: AdapterKind::Integrated,
        driver: String::new(),
        driver_info: String::new(),
        shader_int64: true,
        max_storage_buffer_binding_size: 1 << 30,
        max_buffer_size: 1 << 30,
        max_compute_workgroup_storage_size: shared_bytes,
        max_compute_invocations_per_workgroup: 256,
        max_compute_workgroups_per_dimension: 65_535,
    }
}

#[test]
fn a_leaf_holds_the_largest_power_of_two_that_fits_with_its_length() {
    // 64 KiB on the Intel UHD Graphics and 32 KiB on llvmpipe; 4 bytes hold the length of the leaf.
    assert_eq!(leaf_capacity(&adapter(64 << 10)), 4_096);
    assert_eq!(leaf_capacity(&adapter(32 << 10)), 2_048);
    assert_eq!(leaf_capacity(&adapter((32 << 10) + 12)), 4_096);
    assert_eq!(leaf_capacity(&adapter(16)), 1);
    assert_eq!(leaf_capacity(&adapter(8)), 0);
    assert_eq!(leaf_capacity(&adapter(0)), 0);
}

#[test]
fn leaves_must_ascend_without_overlap_inside_the_keys() {
    assert_eq!(check_leaves(10, &[], 4), Ok(()));
    assert_eq!(check_leaves(10, &[0..4, 4..4, 4..8, 9..10], 4), Ok(()));
    assert_eq!(
        check_leaves(10, &[0..4, 3..6], 4),
        Err(GpuError::InvalidLeaves)
    );
    assert_eq!(
        check_leaves(10, &[4..8, 0..4], 4),
        Err(GpuError::InvalidLeaves)
    );
    assert_eq!(check_leaves(10, &[8..11], 4), Err(GpuError::InvalidLeaves));
    #[allow(clippy::reversed_empty_ranges)]
    let reversed = [5..3];
    assert_eq!(check_leaves(10, &reversed, 4), Err(GpuError::InvalidLeaves));
    assert_eq!(
        check_leaves(10, &[0..5], 4),
        Err(GpuError::LeafTooLarge {
            keys: 5,
            max_keys: 4
        })
    );
}
