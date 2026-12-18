//! Checks the partitions of contiguous cells and the choice among them (METHOD.md, Section 5, R07).

use std::num::NonZeroUsize;

use ralps_core::ContractViolation::{ArithmeticOverflow, CountMismatch, InvalidBoundaries};
use ralps_core::{
    choose_partition, reference_sort, scatter, BlockGrid, Bounds, ContractViolation, CostModel,
    Histogram, Partition, SortKey, SortParameters, TargetLoad, WorkerOffsets,
};

fn nonzero(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).unwrap()
}

/// A target whose overload limit is exactly `limit` keys.
fn limit(limit: u64) -> TargetLoad {
    TargetLoad::new(limit, nonzero(1), nonzero(1), 0)
}

#[test]
fn groups_must_start_at_zero_and_increase() {
    let counts = [3, 0, 4, 1];
    let partition = Partition::from_first_cells(&counts, &[0, 2, 3]).unwrap();
    assert_eq!(partition.counts(), [3, 4, 1]);
    assert_eq!(partition.bin_count(), 3);
    assert_eq!(partition.cells_of(0), Some(0..2));
    assert_eq!(partition.cells_of(2), Some(3..4));
    assert_eq!(partition.cells_of(3), None);
    let bins: Vec<_> = (0..5).map(|cell| partition.bin_of_cell(cell)).collect();
    let outside = Err(ContractViolation::KeyOutsideBounds);
    assert_eq!(bins, [Ok(0), Ok(0), Ok(1), Ok(2), outside]);
    for first_cells in [&[][..], &[1, 2], &[0, 2, 2], &[0, 3, 2], &[0, 4]] {
        let result = Partition::from_first_cells(&counts, first_cells);
        assert_eq!(result, Err(InvalidBoundaries), "{first_cells:?}");
    }
    let none = Partition::from_first_cells(&[], &[]).unwrap();
    assert_eq!((none.bin_count(), none.bin_of_cell(0)), (0, outside));
    assert_eq!(
        Partition::from_first_cells(&[], &[0]),
        Err(InvalidBoundaries)
    );
    let full = Partition::from_first_cells(&[u64::MAX, 1], &[0]);
    assert_eq!(full, Err(ArithmeticOverflow));
    assert_eq!(
        Partition::from_first_cells(&[u64::MAX, 1], &[0, 1])
            .unwrap()
            .counts(),
        [u64::MAX, 1]
    );
}

#[test]
fn chunk_counts_are_grouped_like_the_node() {
    let partition = Partition::from_first_cells(&[3, 0, 4, 1], &[0, 2]).unwrap();
    assert_eq!(partition.group(&[1, 0, 2, 1]), Ok(vec![1, 3]));
    assert_eq!(partition.group(&[0; 4]), Ok(vec![0, 0]));
    assert_eq!(partition.group(&[1, 2, 3]), Err(CountMismatch));
    assert_eq!(partition.group(&[1, 2, 3, 4, 5]), Err(CountMismatch));
    let cells = Partition::cells(&[2, 0, 5]);
    assert_eq!(
        cells,
        Partition::from_first_cells(&[2, 0, 5], &[0, 1, 2]).unwrap()
    );
    assert_eq!(Partition::cells(&[]).bin_count(), 0);
}

#[test]
fn nested_grids_give_their_marginals() {
    fn check<K: SortKey>(keys: &[K], grid_intervals: usize) {
        let parameters = SortParameters {
            grid_intervals,
            small_node_keys: grid_intervals,
            chunk_keys: grid_intervals,
            max_depth: 1,
        };
        let (bounds, config) = (Bounds::of(keys), parameters.validate().unwrap());
        let union = BlockGrid::union(&bounds, &config);
        let counts = Histogram::count(&union, keys).unwrap();
        for coarse in [
            BlockGrid::linear(&bounds, &config),
            BlockGrid::geometric(&bounds, &config),
        ] {
            let partition = Partition::nested(counts.counts(), &union, &coarse).unwrap();
            let marginal = counts.marginal(&union, &coarse).unwrap();
            assert_eq!(partition.counts(), marginal.counts());
            for &key in keys {
                let bin = partition.bin_of_cell(union.cell_of(key).unwrap());
                assert_eq!(bin, coarse.cell_of(key));
            }
        }
        assert_eq!(Partition::nested(&[1], &union, &union), Err(CountMismatch));
    }
    // Example A of docs/research/11-worked-examples.md: marginals [8, 1, 3] and [2, 3, 7].
    let example = [900_u32, 2, 40, 120, 700, 5, 80, 330, 500, 999, 10, 100];
    check(&[1_u32, 1_000], 3);
    check(&example, 3);
    check(&(-500..1_500_i32).collect::<Vec<_>>(), 8);
    check(
        &[
            f64::NEG_INFINITY,
            -2.5,
            -0.0,
            0.0,
            1e-300,
            1.0,
            1e300,
            f64::NAN,
        ],
        4,
    );
    let bounds = Bounds::of(&[1_u32, 1_000]);
    let config = SortParameters {
        grid_intervals: 3,
        ..SortParameters::default()
    };
    let union = BlockGrid::union(&bounds, &config.validate().unwrap());
    let counts = Histogram::count(&union, &example).unwrap();
    assert_eq!(counts.counts(), [2, 3, 3, 1, 3]);
    let linear = BlockGrid::linear(&bounds, &config.validate().unwrap());
    assert_eq!(
        Partition::nested(counts.counts(), &union, &linear)
            .unwrap()
            .counts(),
        [8, 1, 3]
    );
}

#[test]
fn coalescing_merges_neighbours_up_to_the_limit() {
    // Example B of docs/research/11-worked-examples.md, with a limit of 137.5k keys.
    let target = TargetLoad::new(1_000_000, nonzero(8), nonzero(1), 10);
    let counts = [
        50_000, 80_000, 70_000, 480_000, 170_000, 60_000, 50_000, 40_000,
    ];
    let partition = Partition::coalesce(&counts, &target).unwrap();
    assert_eq!(
        partition.counts(),
        [130_000, 70_000, 480_000, 170_000, 110_000, 40_000]
    );
    // Empty cells join the current bin, also before the first key.
    let sparse = Partition::coalesce(&[0, 0, 5, 0, 5, 0], &limit(10)).unwrap();
    assert_eq!(
        (sparse.counts(), sparse.cells_of(0)),
        (&[10][..], Some(0..6))
    );
    let split = Partition::coalesce(&[0, 6, 0, 5, 0], &limit(10)).unwrap();
    // The empty cell 2 joins the first bin, which is still open.
    assert_eq!(
        (split.counts(), split.cells_of(1)),
        (&[6, 5][..], Some(3..5))
    );
    assert_eq!(Partition::coalesce(&[], &limit(10)).unwrap().bin_count(), 0);
    assert_eq!(
        Partition::coalesce(&[0, 0], &limit(0)).unwrap().counts(),
        [0]
    );
    let full = Partition::coalesce(
        &[u64::MAX, 1],
        &TargetLoad::new(u64::MAX, nonzero(1), nonzero(1), 50),
    );
    assert_eq!(full, Err(ArithmeticOverflow));
}

/// A grouping is valid when each bin is within the limit or has at most one nonempty cell.
fn valid(counts: &[u64], first_cells: &[usize], limit: u64) -> bool {
    let partition = Partition::from_first_cells(counts, first_cells).unwrap();
    (0..partition.bin_count()).all(|bin| {
        let cells = &counts[partition.cells_of(bin).unwrap()];
        partition.counts()[bin] <= limit || cells.iter().filter(|&&count| count > 0).count() <= 1
    })
}

#[test]
fn coalescing_uses_the_fewest_valid_bins() {
    // Every array of up to 6 cells with counts 0 to 3, against every grouping of its cells.
    for length in 1..=6_u32 {
        for code in 0..4_u64.pow(length) {
            let counts: Vec<u64> = (0..length).map(|cell| code / 4_u64.pow(cell) % 4).collect();
            for limit_keys in 0..=7 {
                let partition = Partition::coalesce(&counts, &limit(limit_keys)).unwrap();
                let first_cells: Vec<usize> = (0..partition.bin_count())
                    .map(|bin| partition.cells_of(bin).unwrap().start)
                    .collect();
                assert!(
                    valid(&counts, &first_cells, limit_keys),
                    "{counts:?} {limit_keys}"
                );
                let fewest = (0..1_u32 << (length - 1))
                    .map(|mask| {
                        let cuts = (1..length as usize).filter(|cell| mask >> (cell - 1) & 1 == 1);
                        std::iter::once(0).chain(cuts).collect::<Vec<usize>>()
                    })
                    .filter(|first_cells| valid(&counts, first_cells, limit_keys))
                    .map(|first_cells| first_cells.len())
                    .min()
                    .unwrap();
                assert_eq!(partition.bin_count(), fewest, "{counts:?} {limit_keys}");
            }
        }
    }
}

#[test]
fn the_accepted_candidate_with_the_smallest_predicted_time_is_chosen() {
    let model = CostModel {
        workers: nonzero(8),
        ..CostModel::default()
    };
    let counts = [256, 256, 256, 256];
    let whole = Partition::from_first_cells(&counts, &[0]).unwrap();
    let halves = Partition::from_first_cells(&counts, &[0, 2]).unwrap();
    let cells = Partition::cells(&counts);
    let candidates = [whole.clone(), halves.clone(), cells.clone()];
    let (index, estimate) = choose_partition(&model, &candidates).unwrap();
    assert_eq!((index, estimate), (2, model.estimate(cells.counts())));
    assert!(model.estimate(halves.counts()).predicted() > estimate.predicted());
    // Ties keep the first candidate, and a candidate without progress is never chosen.
    assert_eq!(
        choose_partition(&model, &[cells.clone(), cells.clone()])
            .unwrap()
            .0,
        0
    );
    assert_eq!(choose_partition(&model, std::slice::from_ref(&whole)), None);
    assert_eq!(choose_partition(&model, &[]), None);
    // With one worker and the default coefficients no split pays, so the node is a leaf.
    assert_eq!(choose_partition(&CostModel::default(), &candidates), None);
    // A better candidate that is rejected does not hide an accepted one.
    let invalid = CostModel {
        cell: f64::NAN,
        ..model
    };
    assert_eq!(choose_partition(&invalid, &candidates), None);
}

#[test]
fn coalesced_bins_scatter_into_ordered_blocks() {
    fn check<K: SortKey>(keys: &[K], workers: usize) {
        let parameters = SortParameters {
            grid_intervals: 64,
            ..SortParameters::default()
        };
        let grid = BlockGrid::union(&Bounds::of(keys), &parameters.validate().unwrap());
        let cells = Histogram::count(&grid, keys).unwrap();
        let target = TargetLoad::new(keys.len() as u64, nonzero(workers), nonzero(2), 10);
        let partition = Partition::coalesce(cells.counts(), &target).unwrap();
        for bin in 0..partition.bin_count() {
            let range = partition.cells_of(bin).unwrap();
            let nonempty = cells.counts()[range]
                .iter()
                .filter(|&&count| count > 0)
                .count();
            assert!(u128::from(partition.counts()[bin]) <= target.limit() || nonempty == 1);
        }
        let chunks: Vec<&[K]> = keys.chunks(97).collect();
        let rows = chunks
            .iter()
            .map(|chunk| partition.group(Histogram::count(&grid, chunk).unwrap().counts()))
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
        let offsets = WorkerOffsets::new(partition.bin_count(), &rows, &lengths).unwrap();
        assert_eq!(offsets.bins().positions().last(), Some(&keys.len()));
        let bin_of = |key: K| partition.bin_of_cell(grid.cell_of(key)?);
        let mut output = keys.to_vec();
        scatter(&chunks, &offsets, bin_of, &mut output).unwrap();
        for bin in 0..partition.bin_count() {
            let range = offsets.bins().range(bin).unwrap();
            assert_eq!(range.len() as u64, partition.counts()[bin]);
            assert!(output[range.clone()]
                .iter()
                .all(|&key| bin_of(key) == Ok(bin)));
            reference_sort(&mut output[range]);
        }
        let mut sorted = keys.to_vec();
        reference_sort(&mut sorted);
        let bits = |keys: &[K]| keys.iter().map(|key| key.key_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&output), bits(&sorted));
    }
    let skewed: Vec<u64> = (0..5_000_u64)
        .map(|i| (i * i * 7_919) % 100_003 / (1 + i % 50))
        .collect();
    for workers in [1, 4, 16] {
        check(&skewed, workers);
        check(
            &(0..3_000_i32)
                .map(|i| (i % 7) * 1_000 - i)
                .collect::<Vec<_>>(),
            workers,
        );
        check(
            &[
                1.5_f32,
                -0.0,
                0.0,
                f32::NAN,
                -1e30,
                1e30,
                2.0,
                2.0,
                2.0,
                f32::INFINITY,
            ],
            workers,
        );
    }
}
