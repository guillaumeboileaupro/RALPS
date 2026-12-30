//! Checks the grid of sampled splitters as a candidate of every node (P13.3): it is counted beside the union grid,
//! the same score chooses between them, and the output has the bits of `reference_sort` whichever grid wins.

use std::num::NonZeroUsize;

use ralps_core::{
    reference_sort, sort_block, BlockLeaf, BlockSettings, BlockStats, CostModel, Fallback,
    MemoryBudget, Region, SortKey, SortParameters, SAMPLE_KEYS_PER_CELL,
};

fn settings(sampled_splitters: bool, max_depth: usize) -> BlockSettings {
    let parameters = SortParameters {
        grid_intervals: 16,
        small_node_keys: 256,
        chunk_keys: 1_000,
        max_depth,
    };
    BlockSettings {
        config: parameters.validate().unwrap(),
        model: CostModel {
            workers: NonZeroUsize::new(8).unwrap(),
            ..CostModel::default()
        },
        overdecomposition: NonZeroUsize::MIN,
        tolerance_percent: 10,
        fallback: None,
        budget: MemoryBudget::Unlimited,
        detect_presorted: false,
        standard_max_keys: 0,
        sampled_splitters,
    }
}

/// Sort a copy with the recursion and check it bit for bit against `reference_sort`.
fn sort<K: SortKey>(keys: &[K], settings: &BlockSettings) -> (BlockStats, Vec<BlockLeaf>) {
    let mut sorted = keys.to_vec();
    let mut leaves = Vec::new();
    let stats = sort_block(&mut sorted, settings, |leaf| leaves.push(leaf)).unwrap();
    let mut expected = keys.to_vec();
    reference_sort(&mut expected);
    let bits = |keys: &[K]| keys.iter().map(|key| key.key_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&sorted), bits(&expected));
    (stats, leaves)
}

fn largest(leaves: &[BlockLeaf]) -> usize {
    leaves.iter().map(|leaf| leaf.range.len()).max().unwrap()
}

/// 9,900 keys in [10^6, 10^6 + 10^4) and 100 outliers at both ends of the u64 range.
fn cluster() -> Vec<u64> {
    let mut keys: Vec<u64> = (0..9_900_u64)
        .map(|i| 1_000_000 + i * 7_919 % 10_000)
        .collect();
    keys.extend((0..50).map(|i| i * 3));
    keys.extend((0..50).map(|i| u64::MAX - i * 5));
    keys.rotate_left(4_321);
    keys
}

#[test]
fn the_sample_grid_balances_a_cluster_that_the_union_grid_cannot_split() {
    let keys = cluster();
    // One level, so each child of the root is a leaf and shows the chosen grid.
    let (_, union) = sort(&keys, &settings(false, 1));
    let (_, sampled) = sort(&keys, &settings(true, 1));
    assert!(largest(&union) >= 9_900, "{}", largest(&union));
    assert!(largest(&sampled) * 8 < keys.len(), "{}", largest(&sampled));
}

#[test]
fn the_union_grid_still_wins_where_it_balances_the_keys() {
    // Evenly spread keys: the groups of cells of the union grid are already even, so the sample grid gains
    // nothing and the same split is chosen: 8 leaves of about 2,500 keys with both settings.
    let keys: Vec<u64> = (0..20_000_u64)
        .map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .collect();
    let union = sort(&keys, &settings(false, 1));
    let sampled = sort(&keys, &settings(true, 1));
    assert_eq!(sampled, union);
    assert_eq!(union.1.len(), 8);
    assert!(largest(&union.1) * 7 < keys.len());
}

#[test]
fn repeated_keys_are_sorted_whichever_grid_wins() {
    // Few distinct values: the quantiles repeat, and the grid removes the repeats.
    let few: Vec<u64> = (0..30_000_u64).map(|i| i * 7_919 % 5).collect();
    // One value holds most keys, the case where sampled splitters lost in P11.3.
    let mut heavy = vec![42_u64; 25_000];
    heavy.extend((0..5_000_u64).map(|i| i * 1_000_003));
    heavy.rotate_left(777);
    for keys in [few, heavy] {
        for max_depth in [1, 8] {
            let (stats, leaves) = sort(&keys, &settings(true, max_depth));
            assert_eq!(
                leaves.iter().map(|leaf| leaf.range.len()).sum::<usize>(),
                keys.len()
            );
            assert!(stats.splits <= keys.len());
        }
    }
}

#[test]
fn floats_keep_their_bits() {
    let mut keys: Vec<f64> = (0..12_000)
        .map(|i| ((i * 7_919) % 12_000) as f64 / 7.0 - 800.0)
        .collect();
    keys.extend([
        f64::NAN,
        -f64::NAN,
        -0.0,
        0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ]);
    keys.extend((0..2_000).map(|i| 1e300 * (i as f64 + 1.0)));
    keys.rotate_left(1_234);
    for max_depth in [1, 8] {
        sort(&keys, &settings(true, max_depth));
    }
}

#[test]
fn with_a_fallback_every_grid_is_counted_and_the_output_is_unchanged() {
    let with_fallback = |sampled| BlockSettings {
        fallback: Some(Fallback {
            sample_keys: 512,
            quantile_bins: 64,
            digit_bits: 6,
        }),
        ..settings(sampled, 8)
    };
    let keys = cluster();
    sort(&keys, &with_fallback(false));
    sort(&keys, &with_fallback(true));
}

#[test]
fn the_metadata_bound_covers_the_sample_grid() {
    let off = settings(false, 8).max_cells().unwrap();
    let on = settings(true, 8).max_cells().unwrap();
    // One cell per boundary of the sample grid, which has one bin per cell of the union grid, and one more per
    // region.
    assert_eq!(on, off + Region::ALL.len());
    assert_eq!(SAMPLE_KEYS_PER_CELL, 16);
}
