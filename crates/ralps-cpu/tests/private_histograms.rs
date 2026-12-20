//! Compares the private histograms of the chunks with sequential counts (METHOD.md, Sections 4 and 6,
//! R05, R10).

use std::num::NonZeroUsize;

use ralps_core::ContractViolation::KeyOutsideBounds;
use ralps_core::{
    reference_sort, scatter, BlockGrid, Bounds, Histogram, SortConfig, SortKey, SortParameters,
    WorkerOffsets,
};
use ralps_cpu::{count_chunks, CpuPool};

fn pools() -> Vec<CpuPool> {
    [1, 2, 3, 8]
        .into_iter()
        .map(|workers| CpuPool::new(NonZeroUsize::new(workers).unwrap()).unwrap())
        .collect()
}

fn config(chunk_keys: usize) -> SortConfig {
    let parameters = SortParameters {
        grid_intervals: 4,
        small_node_keys: 4,
        chunk_keys,
        max_depth: 8,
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

/// Cell of a key from its definition: the last cell whose smallest possible key is not above the key.
/// It reads the stored boundaries and does not call the search of the core.
fn cell_by_scan<K: SortKey>(grid: &BlockGrid<K>, key: K) -> usize {
    let interior = grid.region(key.region()).unwrap().interior();
    let below = interior
        .iter()
        .filter(|boundary| boundary.total_order(&key).is_le())
        .count();
    grid.region_cells(key.region()).start + below
}

/// Check the histogram of each chunk for every pool, then use them for a scatter.
fn check<K: SortKey>(keys: &[K], chunk_keys: usize, pools: &[CpuPool]) {
    let config = config(chunk_keys);
    let grid = BlockGrid::union(&Bounds::of(keys), &config);
    let expected: Vec<Vec<u64>> = keys
        .chunks(chunk_keys)
        .map(|chunk| {
            let mut counts = vec![0; grid.cell_count()];
            for &key in chunk {
                counts[cell_by_scan(&grid, key)] += 1;
            }
            counts
        })
        .collect();
    for pool in pools {
        let rows = count_chunks(pool, &grid, keys, &config).unwrap();
        let counts: Vec<&[u64]> = rows.iter().map(Histogram::counts).collect();
        assert_eq!(counts, expected, "{} workers", pool.workers());

        // The rows reserve the ranges of a scatter that places every key in its cell.
        let chunks: Vec<&[K]> = keys.chunks(chunk_keys).collect();
        let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
        let offsets = WorkerOffsets::new(grid.cell_count(), &rows, &lengths).unwrap();
        let mut output = keys.to_vec();
        scatter(&chunks, &offsets, |key| grid.cell_of(key), &mut output).unwrap();
        for cell in 0..grid.cell_count() {
            reference_sort(&mut output[offsets.bins().range(cell).unwrap()]);
        }
        let mut sorted = keys.to_vec();
        reference_sort(&mut sorted);
        let bits = |keys: &[K]| keys.iter().map(|key| key.key_bits()).collect::<Vec<_>>();
        assert!(bits(&output) == bits(&sorted));
    }
}

#[test]
fn every_key_type_has_the_sequential_counts_for_every_number_of_workers() {
    let pools = pools();
    let values = random_values(1, 10_007);
    for chunk_keys in [100, 1_000, 10_006, 10_007, 50_000] {
        check(&map(&values, |bits| bits as u32), chunk_keys, &pools);
        check(&values, chunk_keys, &pools);
        check(&map(&values, |bits| bits as i32), chunk_keys, &pools);
        check(&map(&values, |bits| bits as i64), chunk_keys, &pools);
        // Any bits are a valid float: these include NaNs, both signs and every exponent.
        check(
            &map(&values, |bits| f32::from_bits(bits as u32)),
            chunk_keys,
            &pools,
        );
        check(&map(&values, f64::from_bits), chunk_keys, &pools);
    }
}

fn map<K>(values: &[u64], key: impl Fn(u64) -> K) -> Vec<K> {
    values.iter().copied().map(key).collect()
}

#[test]
fn skewed_and_tiny_nodes_are_counted() {
    let pools = pools();
    // Sorted keys put each chunk in a few cells. One hot key fills one cell of most chunks.
    let mut sorted = random_values(2, 5_000);
    sorted.sort_unstable();
    check(&sorted, 64, &pools);
    let hot: Vec<i64> = (0..5_000)
        .map(|index| if index % 97 == 0 { index } else { -3 })
        .collect();
    check(&hot, 64, &pools);
    check(&[7_u32; 1_000], 64, &pools);
    check(
        &[-0.0_f64, 0.0, f64::NAN, f64::INFINITY, f64::MIN, 1.0],
        4,
        &pools,
    );
    check(&[5_u64], 4, &pools);
}

#[test]
fn no_key_gives_no_histogram() {
    let grid = BlockGrid::<u32>::union(&Bounds::of(&[1, 100]), &config(4));
    for pool in pools() {
        assert_eq!(count_chunks(&pool, &grid, &[], &config(4)), Ok(Vec::new()));
    }
}

#[test]
fn a_key_outside_the_bounds_is_an_error_in_any_chunk() {
    let config = config(64);
    let mut keys: Vec<u32> = (0..1_000).map(|index| 10 + index % 500).collect();
    let grid = BlockGrid::union(&Bounds::of(&keys), &config);
    for pool in pools() {
        for position in [0, 500, 999] {
            for outside in [9, 510, u32::MAX] {
                let inside = std::mem::replace(&mut keys[position], outside);
                let result = count_chunks(&pool, &grid, &keys, &config);
                assert_eq!(result, Err(KeyOutsideBounds), "{position} {outside}");
                keys[position] = inside;
            }
        }
        // The pool still counts after an error.
        assert_eq!(
            count_chunks(&pool, &grid, &keys, &config).unwrap().len(),
            16
        );
    }
}
