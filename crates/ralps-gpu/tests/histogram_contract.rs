//! Checks what the bounds and histogram shaders receive (P09.3): the regions of each key type, the shape of a
//! dispatch and the flat grid. No test needs a GPU.

use ralps_core::{BlockGrid, Bounds, Region, SortKey, SortParameters};
use ralps_gpu::{grid_shape, AdapterKind, AdapterSummary, FlatGrid, GpuError, OrderedRegions};

/// Keys of every region of the type, extremes included.
fn special_f64() -> Vec<f64> {
    vec![
        f64::from_bits(0xFFF8_0000_0000_0001),
        f64::NEG_INFINITY,
        f64::MIN,
        -1.0,
        -f64::from_bits(1),
        -0.0,
        0.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        1.0,
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
        f64::from_bits(0x7FFF_FFFF_FFFF_FFFF),
    ]
}

fn special_f32() -> Vec<f32> {
    special_f64()
        .into_iter()
        .map(|key| key as f32)
        .chain([f32::from_bits(1), -f32::from_bits(1)])
        .collect()
}

/// Every key finds its own region, and the regions are in ascending order.
fn assert_regions<K: SortKey>(keys: &[K], expected: &[Region]) {
    let regions = OrderedRegions::of::<K>();
    let found: Vec<Region> = regions.slots().iter().map(|&(region, _)| region).collect();
    assert_eq!(found, expected);
    assert_eq!(regions.slots()[0].1, 0);
    for &key in keys {
        let slot = regions.slot_of(key.to_ordered());
        assert_eq!(regions.slots()[slot].0, key.region(), "{key:?}");
    }
}

#[test]
fn each_key_type_has_its_regions_in_order() {
    use Region::*;
    let integers = [Negative, Zero, Positive];
    assert_regions(&[0_u64, 1, u64::MAX], &[Zero, Positive]);
    assert_regions(&[0_u32, 1, u32::MAX], &[Zero, Positive]);
    assert_regions(&[i64::MIN, -1, 0, 1, i64::MAX], &integers);
    assert_regions(&[i32::MIN, -1, 0, 1, i32::MAX], &integers);
    let floats = [
        NegativeNan,
        NegativeInfinity,
        Negative,
        Zero,
        Positive,
        PositiveInfinity,
        PositiveNan,
    ];
    assert_regions(&special_f64(), &floats);
    assert_regions(&special_f32(), &floats);
    // The two zeros share a region, and the region of u64 keys starts at 1.
    let u64_regions = OrderedRegions::of::<u64>();
    assert_eq!(u64_regions.slots(), &[(Zero, 0), (Positive, 1)]);
}

/// The ordered encoding of a key, which only a bound on `SortKey` can call outside `ralps-core`.
fn ordered<K: SortKey>(key: K) -> u64 {
    key.to_ordered()
}

fn adapter(per_dimension: u32, binding: u64) -> AdapterSummary {
    AdapterSummary {
        name: "gpu".to_string(),
        kind: AdapterKind::Integrated,
        driver: String::new(),
        driver_info: String::new(),
        shader_int64: true,
        max_storage_buffer_binding_size: binding,
        max_buffer_size: binding,
        max_compute_workgroup_storage_size: 32 << 10,
        max_compute_invocations_per_workgroup: 256,
        max_compute_workgroups_per_dimension: per_dimension,
    }
}

#[test]
fn a_large_dispatch_uses_rows_of_workgroups() {
    let gpu = adapter(10, 1 << 30);
    assert_eq!(grid_shape(1, 4, &gpu), Ok((1, 1)));
    assert_eq!(grid_shape(40, 4, &gpu), Ok((10, 1)));
    // One workgroup more than a row: two rows, the second one with idle workgroups.
    assert_eq!(grid_shape(41, 4, &gpu), Ok((10, 2)));
    assert_eq!(grid_shape(400, 4, &gpu), Ok((10, 10)));
    let error = GpuError::TooLarge {
        keys: 401,
        max_keys: 400,
    };
    assert_eq!(grid_shape(401, 4, &gpu), Err(error));
    // The binding is the smaller limit: 100 keys of 8 bytes.
    let error = GpuError::TooLarge {
        keys: 101,
        max_keys: 100,
    };
    assert_eq!(grid_shape(101, 4, &adapter(10, 800)), Err(error));
}

#[test]
fn the_flat_grid_keeps_the_cells_of_each_region() {
    let config = SortParameters {
        grid_intervals: 8,
        small_node_keys: 64,
        chunk_keys: 4_096,
        max_depth: 4,
    }
    .validate()
    .unwrap();
    let keys = [-5_i64, -1, 0, 0, 3, 1_000];
    let grid = BlockGrid::union(&Bounds::of(&keys), &config);
    let flat = FlatGrid::of(&grid).unwrap();
    assert_eq!(flat.cells, grid.cell_count());
    assert_eq!(flat.firsts.len(), 3);
    let mut interior = 0;
    for (slot, region) in [Region::Negative, Region::Zero, Region::Positive]
        .into_iter()
        .enumerate()
    {
        let cells = grid.region(region).unwrap();
        let first = grid.region_cells(region).start as u32;
        let count = cells.interior().len() as u32;
        assert_eq!(
            flat.grids[slot * 4..slot * 4 + 4],
            [1, first, interior, count],
            "{region:?}"
        );
        let range = cells.range();
        let expected = [ordered(range.min()), ordered(range.max())];
        assert_eq!(flat.ranges[slot * 2..slot * 2 + 2], expected);
        interior += count;
    }
    assert_eq!(flat.interior.len(), interior as usize);

    // A region without keys has no grid, and an empty block has no cell.
    let positive = BlockGrid::union(&Bounds::of(&[3_i64, 9]), &config);
    let flat = FlatGrid::of(&positive).unwrap();
    assert_eq!(flat.grids[..8], [0; 8]);
    assert_eq!(flat.grids[8], 1);
    let empty = FlatGrid::of(&BlockGrid::union(&Bounds::<i64>::EMPTY, &config)).unwrap();
    assert_eq!(empty.cells, 0);
}
