//! Checks the exact union counts against R04 and Lemmas 1 and 2 of METHOD.md.

use ralps_core::{
    BlockGrid, Bounds, ContractViolation, Region, RegionGrid, SortConfig, SortKey, SortParameters,
    UnionHistogram,
};

fn config(grid_intervals: usize) -> SortConfig {
    let parameters = SortParameters {
        grid_intervals,
        small_node_keys: grid_intervals,
        chunk_keys: grid_intervals,
        max_depth: 1,
    };
    parameters.validate().unwrap()
}

/// Build the grid of a block, count its keys and check the sums.
fn profile<K: SortKey>(keys: &[K], intervals: usize) -> (BlockGrid<K>, UnionHistogram) {
    let grid = BlockGrid::union(&Bounds::of(keys), &config(intervals));
    let histogram = UnionHistogram::count(&grid, keys).unwrap();
    assert_eq!(histogram.counts().len(), grid.cell_count());
    assert_eq!(histogram.total(), Ok(keys.len() as u64));
    for region in Region::ALL {
        let counted: u64 = histogram.counts()[grid.region_cells(region)].iter().sum();
        let expected = keys.iter().filter(|key| key.region() == region).count();
        assert_eq!(counted, expected as u64, "{region:?}");
    }
    (grid, histogram)
}

#[test]
fn worked_example_has_the_documented_counts() {
    let keys: Vec<u64> = (1..=1_000).collect();
    let (grid, histogram) = profile(&keys, 3);
    // The boundaries are 10, 100, 334 and 667.
    assert_eq!(histogram.counts(), [9, 90, 234, 333, 334]);
    assert_eq!(grid.region_cells(Region::Positive), 0..5);

    // The interval direction follows the key order, so the counts are not the mirrored counts.
    let keys: Vec<i32> = (-1_000..=-1).collect();
    let (_, histogram) = profile(&keys, 3);
    assert_eq!(histogram.counts(), [333, 333, 234, 90, 10]);
}

#[test]
fn every_boundary_belongs_to_the_cell_above_it() {
    for mask in 0..32_u32 {
        // Every subset of the interior keys 2 to 6, for a region from 1 to 7.
        let boundaries: Vec<u32> = (2..=6).filter(|key| mask >> (key - 2) & 1 == 1).collect();
        let bounds = Bounds::of(&[1, 7]);
        let grid =
            RegionGrid::from_candidates(&bounds, Region::Positive, boundaries.clone()).unwrap();
        for key in 1..=7 {
            let expected = boundaries
                .iter()
                .filter(|&&boundary| boundary <= key)
                .count();
            assert_eq!(grid.cell_of(key), Ok(expected), "{boundaries:?} {key}");
        }
        for key in [0, 8, u32::MAX] {
            assert_eq!(grid.cell_of(key), Err(ContractViolation::KeyOutsideBounds));
        }
    }
}

#[test]
fn cells_follow_the_key_order_across_regions() {
    let nan = |bits: u32| f32::from_bits(bits);
    let mut keys = vec![
        nan(0xffc0_0005),
        nan(0xffc0_0001),
        f32::NEG_INFINITY,
        -1e30,
        -2.0,
        -f32::from_bits(1),
        -0.0,
        0.0,
        f32::from_bits(1),
        1.0,
        1e30,
        f32::INFINITY,
        nan(0x7f80_0001),
        nan(0x7fc0_0005),
    ];
    let (grid, histogram) = profile(&keys, 4);
    let cells: Vec<usize> = keys.iter().map(|&key| grid.cell_of(key).unwrap()).collect();
    assert!(cells.windows(2).all(|pair| pair[0] <= pair[1]), "{cells:?}");
    assert_eq!(cells[0], 0);
    assert_eq!(cells[13], grid.cell_count() - 1);
    // Both zeros are in the single cell of their region, as are the two positive NaNs.
    assert_eq!(cells[6], cells[7]);
    assert_eq!(cells[12], cells[13]);
    assert_eq!(histogram.counts()[cells[6]], 2);

    // The order of the keys does not change the counts.
    keys.reverse();
    assert_eq!(profile(&keys, 4).1, histogram);
}

#[test]
fn constant_and_empty_blocks_are_counted() {
    let (grid, histogram) = profile::<f64>(&[], 4);
    assert_eq!(grid.cell_count(), 0);
    assert!(histogram.counts().is_empty());
    assert_eq!(profile(&[7_i64; 100], 4).1.counts(), [100]);
    assert_eq!(profile(&[i64::MIN], 4).1.counts(), [1]);
    assert_eq!(profile(&[f64::NAN; 3], 4).1.counts(), [3]);
    assert_eq!(
        profile(&[u64::MAX - 1, u64::MAX, u64::MAX], 4).1.counts(),
        [3]
    );
}

#[test]
fn keys_outside_the_bounds_are_errors() {
    fn rejects<K: SortKey>(inside: &[K], outside: K) {
        let grid = BlockGrid::union(&Bounds::of(inside), &config(4));
        assert_eq!(
            grid.cell_of(outside),
            Err(ContractViolation::KeyOutsideBounds)
        );
        let keys = [inside, &[outside]].concat();
        let result = UnionHistogram::count(&grid, &keys);
        assert_eq!(result, Err(ContractViolation::KeyOutsideBounds));
    }
    rejects(&[10_u32, 20], 9);
    rejects(&[10_u32, 20], 21);
    // These regions have no key in the block.
    rejects(&[10_i32, 20], -1);
    rejects(&[10_u64, 20], 0);
    rejects(&[1.0_f64, 2.0], f64::NAN);
    rejects(&[1.0_f64, 2.0], f64::INFINITY);
    rejects::<f64>(&[], 1.0);
    // Equal as numbers, but the negative zero is below the bounds.
    rejects(&[0.0_f32, 1.0], -0.0);
    rejects(
        &[f64::from_bits(0x7ff8_0000_0000_0001)],
        f64::from_bits(0x7ff8_0000_0000_0002),
    );
}

#[test]
fn chunks_can_be_counted_separately_and_merged_in_any_order() {
    let keys: Vec<i64> = (0..10_000_i64)
        .map(|index| (index - 5_000).pow(3))
        .collect();
    let (grid, expected) = profile(&keys, 16);
    for size in [1, 7, 4_096, 20_000] {
        let parts: Vec<UnionHistogram> = keys
            .chunks(size)
            .map(|chunk| UnionHistogram::count(&grid, chunk).unwrap())
            .collect();
        let empty = UnionHistogram::count(&grid, &[]).unwrap();
        let forward = parts.iter().try_fold(empty.clone(), UnionHistogram::merge);
        let backward = parts.iter().rev().try_fold(empty, UnionHistogram::merge);
        assert_eq!(forward.as_ref(), Ok(&expected));
        assert_eq!(backward.as_ref(), Ok(&expected));
    }
}
