//! Checks the marginal histograms against Lemma 2 of METHOD.md.

use ralps_core::{
    BlockGrid, Bounds, ContractViolation, Histogram, Region, RegionGrid, SortConfig, SortKey,
    SortParameters,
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

/// Check both marginals against a direct count on each grid, and return them.
fn marginals<K: SortKey>(keys: &[K], bounds: &Bounds<K>, intervals: usize) -> [Histogram; 2] {
    let config = config(intervals);
    let union = BlockGrid::union(bounds, &config);
    let counts = Histogram::count(&union, keys).unwrap();
    [
        BlockGrid::linear(bounds, &config),
        BlockGrid::geometric(bounds, &config),
    ]
    .map(|grid| {
        let marginal = counts.marginal(&union, &grid).unwrap();
        assert_eq!(marginal, Histogram::count(&grid, keys).unwrap());
        assert_eq!(marginal.total(), Ok(keys.len() as u64));
        marginal
    })
}

#[test]
fn worked_example_has_the_documented_marginals() {
    // Example A of docs/research/11-worked-examples.md.
    let keys = [900_u32, 2, 40, 120, 700, 5, 80, 330, 500, 999, 10, 100];
    let bounds = Bounds::of(&[1, 1_000]);
    let union = BlockGrid::union(&bounds, &config(3));
    assert_eq!(
        Histogram::count(&union, &keys).unwrap().counts(),
        [2, 3, 3, 1, 3]
    );
    let [linear, geometric] = marginals(&keys, &bounds, 3);
    assert_eq!(linear.counts(), [8, 1, 3]);
    assert_eq!(geometric.counts(), [2, 3, 7]);
}

#[test]
fn marginals_match_direct_counts_in_every_region() {
    fn check<K: SortKey>(keys: &[K]) {
        for intervals in [2, 3, 8, 100] {
            marginals(keys, &Bounds::of(keys), intervals);
        }
    }
    check::<u32>(&[]);
    check(&[5_u64; 10]);
    check(&(0..2_000_u32).collect::<Vec<_>>());
    check(&(-500..1_500_i32).collect::<Vec<_>>());
    check(&[i64::MIN, -7, -1, 0, 0, 1, 2, 3, 1 << 40, i64::MAX]);
    check(&[u64::MAX - 1, u64::MAX]);
    let nan = |payload: u32| f32::from_bits(0x7fc0_0000 | payload);
    check(&[
        -nan(3),
        -nan(1),
        f32::NEG_INFINITY,
        f32::MIN,
        -2.5,
        -f32::MIN_POSITIVE,
        -0.0,
        0.0,
        f32::from_bits(1),
        1.0,
        1.5,
        f32::MAX,
        f32::INFINITY,
        nan(1),
        nan(7),
    ]);
}

#[test]
fn every_pair_of_small_grids_is_nested_or_rejected() {
    let bounds = Bounds::of(&[1_u32, 7]);
    let grid = |mask: u32| {
        let boundaries = (2..=6).filter(|key| mask >> (key - 2) & 1 == 1).collect();
        RegionGrid::from_candidates(&bounds, Region::Positive, boundaries).unwrap()
    };
    for fine_mask in 0..32 {
        for coarse_mask in 0..32 {
            let (fine, coarse) = (grid(fine_mask), grid(coarse_mask));
            let parents = fine.parent_cells(&coarse);
            if coarse_mask & !fine_mask != 0 {
                // A boundary of the coarse grid would split a cell of the fine grid.
                assert_eq!(parents, Err(ContractViolation::InvalidBoundaries));
                continue;
            }
            let parents = parents.unwrap();
            assert_eq!(parents.len(), fine.cell_count());
            for key in 1..=7 {
                let parent = parents[fine.cell_of(key).unwrap()];
                assert_eq!(
                    coarse.cell_of(key),
                    Ok(parent),
                    "{fine_mask} {coarse_mask} {key}"
                );
            }
        }
    }
}

#[test]
fn grids_that_do_not_match_are_errors() {
    let config = config(3);
    let keys = [1_i32, 5, 20, 1_000];
    let bounds = Bounds::of(&keys);
    let union = BlockGrid::union(&bounds, &config);
    let counts = Histogram::count(&union, &keys).unwrap();

    // The geometric boundaries are missing from the linear grid.
    let linear = BlockGrid::linear(&bounds, &config);
    let geometric = BlockGrid::geometric(&bounds, &config);
    let linear_counts = Histogram::count(&linear, &keys).unwrap();
    let result = linear_counts.marginal(&linear, &geometric);
    assert_eq!(result, Err(ContractViolation::InvalidBoundaries));

    // Another minimum, another maximum, an additional region and a missing region.
    for other in [&[2, 1_000][..], &[1, 999], &[-1, 1, 1_000], &[-1]] {
        let grid = BlockGrid::linear(&Bounds::of(other), &config);
        let result = counts.marginal(&union, &grid);
        assert_eq!(
            result,
            Err(ContractViolation::InvalidBoundaries),
            "{other:?}"
        );
    }

    // The histogram was counted on another grid.
    let result = linear_counts.marginal(&union, &linear);
    assert_eq!(result, Err(ContractViolation::CountMismatch));
}
