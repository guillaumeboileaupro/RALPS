//! Checks that the index of a region grid gives the cell of a direct count of the boundaries (P08.3).

use ralps_core::{
    BlockGrid, Bounds, Region, RegionGrid, SortConfig, SortKey, SortParameters,
    INDEX_ENTRIES_PER_CELL,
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

fn random_values(seed: u64, count: usize) -> Vec<u64> {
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

/// Cell of `key` by a direct count of the boundaries at or below it.
fn counted_cell<K: SortKey>(grid: &RegionGrid<K>, key: K) -> usize {
    let below = |boundary: &&K| boundary.total_order(&key).is_le();
    grid.interior().iter().filter(below).count()
}

/// Compare every key and every boundary, with its neighbours, with the direct count. Return whether
/// a region grid has an index.
fn check<K: SortKey>(keys: &[K], neighbours: impl Fn(K) -> Vec<K>, grid_intervals: usize) -> bool {
    let bounds = Bounds::of(keys);
    let grid = BlockGrid::union(&bounds, &config(grid_intervals));
    let mut indexed = false;
    for region in Region::ALL {
        let Some(region_grid) = grid.region(region) else {
            continue;
        };
        let bytes = region_grid.index_bytes();
        assert!(bytes <= region_grid.cell_count() * INDEX_ENTRIES_PER_CELL * 4);
        indexed |= bytes > 0;
        let range = region_grid.range();
        let mut probes = vec![range.min(), range.max()];
        for &boundary in region_grid.interior() {
            probes.extend(neighbours(boundary));
        }
        probes.extend(keys.iter().copied().filter(|key| key.region() == region));
        let inside =
            |key: &K| range.min().total_order(key).is_le() && key.total_order(&range.max()).is_le();
        for key in probes.into_iter().filter(inside) {
            let cell = grid.region_cells(region).start + counted_cell(region_grid, key);
            assert_eq!(
                region_grid.cell_of(key),
                Ok(cell - grid.region_cells(region).start)
            );
            assert_eq!(grid.cell_of(key), Ok(cell), "{key:?}");
        }
    }
    indexed
}

fn integer_neighbours(key: u64) -> Vec<u64> {
    vec![key.saturating_sub(1), key, key.saturating_add(1)]
}

#[test]
fn indexed_cells_are_the_counted_cells_for_integers() {
    let random = random_values(7, 20_000);
    let shifted: Vec<u64> = random.iter().map(|key| key >> 20).collect();
    let small: Vec<u64> = random.iter().map(|key| key % 5_000).collect();
    // Many geometric boundaries in a few distances, near the minimum.
    let skewed: Vec<u64> = random.iter().map(|key| key >> (key % 64)).collect();
    for (keys, intervals) in [
        (&random, 256),
        (&shifted, 256),
        (&small, 256),
        (&skewed, 256),
        (&random, 3),
        (&skewed, 1_024),
    ] {
        let indexed = check(keys, integer_neighbours, intervals);
        // Grids of a few cells have no index, and large grids have one.
        assert_eq!(indexed, intervals >= 256, "{intervals}");
    }
    let signed: Vec<i64> = random.iter().map(|&key| key as i64).collect();
    let neighbours = |key: i64| vec![key.saturating_sub(1), key, key.saturating_add(1)];
    assert!(check(&signed, neighbours, 256));
    let narrow: Vec<u32> = random.iter().map(|&key| (key as u32) % 70_000).collect();
    let neighbours = |key: u32| vec![key.saturating_sub(1), key, key.saturating_add(1)];
    assert!(check(&narrow, neighbours, 256));
}

#[test]
fn indexed_cells_are_the_counted_cells_for_floats() {
    let random = random_values(11, 20_000);
    let mut keys: Vec<f64> = random
        .iter()
        .map(|&bits| f64::from_bits(bits >> 2) * if bits & 1 == 0 { 1.0 } else { -1.0 })
        .collect();
    keys.extend([
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        -f64::NAN,
    ]);
    keys.extend(random.iter().map(|&bits| (bits % 1_000) as f64 / 7.0));
    let neighbours = |key: f64| {
        let bits = key.to_bits();
        vec![
            f64::from_bits(bits.wrapping_sub(1)),
            key,
            f64::from_bits(bits + 1),
        ]
    };
    assert!(check(&keys, neighbours, 256));
    let narrow: Vec<f32> = keys.iter().map(|&key| key as f32).collect();
    let neighbours = |key: f32| {
        let bits = key.to_bits();
        vec![
            f32::from_bits(bits.wrapping_sub(1)),
            key,
            f32::from_bits(bits + 1),
        ]
    };
    assert!(check(&narrow, neighbours, 256));
}

#[test]
fn keys_outside_the_bounds_are_still_errors() {
    let keys = random_values(3, 5_000);
    let low = *keys.iter().min().unwrap();
    let high = *keys.iter().max().unwrap();
    let grid = BlockGrid::union(&Bounds::of(&keys), &config(256));
    let region = grid.region(Region::Positive).unwrap();
    // The most precise index within the limit is chosen, and each step of precision doubles its size.
    let limit = region.cell_count() * INDEX_ENTRIES_PER_CELL * 4;
    assert!(region.index_bytes() > limit / 2, "{}", region.index_bytes());
    assert!(region.cell_of(low - 1).is_err());
    assert!(region.cell_of(high + 1).is_err());
    assert_eq!(region.cell_of(high), Ok(region.cell_count() - 1));
}
