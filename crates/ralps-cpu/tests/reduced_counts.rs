//! Checks the parallel sum of the private histograms (METHOD.md, Section 12, R05, R10).

use std::num::NonZeroUsize;

use ralps_core::ContractViolation::{ArithmeticOverflow, CountMismatch};
use ralps_core::{BlockGrid, Bounds, Histogram, SortKey, SortParameters};
use ralps_cpu::{count_chunks, reduce_counts, CpuPool};

fn pools() -> Vec<CpuPool> {
    [1, 2, 3, 8]
        .into_iter()
        .map(|workers| CpuPool::new(NonZeroUsize::new(workers).unwrap()).unwrap())
        .collect()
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

#[test]
fn sums_are_exact_for_every_shape_and_number_of_workers() {
    let pools = pools();
    // Numbers of cells around the size of one task, and up to several tasks.
    for cells in [0, 1, 127, 128, 129, 5_000] {
        for chunks in [0, 1, 2, 17] {
            let rows: Vec<Vec<u64>> = (0..chunks)
                .map(|chunk| {
                    let values = random_values(chunk as u64, cells);
                    values.into_iter().map(|value| value >> 8).collect()
                })
                .collect();
            // The expected sums are computed cell by cell in 128 bits.
            let expected: Vec<u128> = (0..cells)
                .map(|cell| rows.iter().map(|row| u128::from(row[cell])).sum())
                .collect();
            for pool in &pools {
                let totals = reduce_counts(pool, cells, &rows).unwrap();
                let totals: Vec<u128> = totals.into_iter().map(u128::from).collect();
                assert_eq!(totals, expected, "{cells} cells, {chunks} chunks");
            }
        }
    }
}

#[test]
fn reduced_histograms_are_the_counts_of_the_whole_node() {
    fn check<K: SortKey>(keys: &[K]) {
        let parameters = SortParameters {
            grid_intervals: 600,
            small_node_keys: 600,
            chunk_keys: 1_500,
            max_depth: 8,
        };
        let config = parameters.validate().unwrap();
        let grid = BlockGrid::union(&Bounds::of(keys), &config);
        let whole = Histogram::count(&grid, keys).unwrap();
        for pool in pools() {
            let rows = count_chunks(&pool, &grid, keys, &config).unwrap();
            let totals = reduce_counts(&pool, grid.cell_count(), &rows).unwrap();
            assert_eq!(totals, whole.counts());
            assert_eq!(totals.iter().sum::<u64>(), keys.len() as u64);
            // The order of the chunks does not matter.
            let reversed: Vec<Histogram> = rows.into_iter().rev().collect();
            assert_eq!(
                reduce_counts(&pool, totals.len(), &reversed).unwrap(),
                totals
            );
        }
    }
    let values = random_values(3, 20_011);
    check(&values);
    check(&values.iter().map(|&bits| bits as i64).collect::<Vec<_>>());
    check(
        &values
            .iter()
            .map(|&bits| f64::from_bits(bits))
            .collect::<Vec<_>>(),
    );
    check(&[5_u32; 4_000]);
    check::<u32>(&[]);
}

#[test]
fn errors_do_not_depend_on_the_workers_or_on_the_order_of_the_rows() {
    const CELLS: usize = 4_000;
    let zeros = vec![0_u64; CELLS];
    let with = |cell: usize, count| {
        let mut row = zeros.clone();
        row[cell] = count;
        row
    };
    for pool in pools() {
        let reduce = |rows: &[Vec<u64>]| reduce_counts(&pool, CELLS, rows);
        for cell in [0, 1_500, CELLS - 1] {
            // The largest sum is accepted, and one more key is an error in any order.
            let fits = [with(cell, u64::MAX - 1), zeros.clone(), with(cell, 1)];
            assert_eq!(reduce(&fits).unwrap()[cell], u64::MAX);
            let (large, two) = (with(cell, u64::MAX - 1), with(cell, 2));
            for rows in [[large.clone(), two.clone()], [two, large]] {
                assert_eq!(reduce(&rows), Err(ArithmeticOverflow), "{cell}");
            }
        }
        // A row of another length comes before an overflow, wherever it is.
        let overflow = [with(0, u64::MAX), with(0, 1)];
        for length in [0, CELLS - 1, CELLS + 1] {
            for position in 0..=2 {
                let mut rows = overflow.to_vec();
                rows.insert(position, vec![0; length]);
                assert_eq!(reduce(&rows), Err(CountMismatch), "{length} {position}");
            }
        }
    }
}
