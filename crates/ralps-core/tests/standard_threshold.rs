//! Checks the size below which a block is sorted by the standard sort (P13.2): a block of more than one key
//! and at most `standard_max_keys` keys is one leaf sorted by `reference_sort`, and any other block is sorted as
//! before.

use std::num::NonZeroUsize;

use ralps_core::{
    reference_sort, sort_block, standard_leaf, BlockLeaf, BlockSettings, BlockStats, CostModel,
    LeafReason, MemoryBudget, SortKey, SortParameters,
};

fn settings(standard_max_keys: usize, detect_presorted: bool) -> BlockSettings {
    let parameters = SortParameters {
        grid_intervals: 4,
        small_node_keys: 8,
        chunk_keys: 64,
        max_depth: 8,
    };
    BlockSettings {
        config: parameters.validate().unwrap(),
        model: CostModel {
            workers: NonZeroUsize::new(64).unwrap(),
            ..CostModel::default()
        },
        overdecomposition: NonZeroUsize::MIN,
        tolerance_percent: 10,
        fallback: None,
        budget: MemoryBudget::Unlimited,
        detect_presorted,
        standard_max_keys,
        sampled_splitters: false,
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
    assert_eq!(bits(&sorted), bits(&expected), "{keys:?}");
    (stats, leaves)
}

fn standard(leaves: &[BlockLeaf], keys: usize) -> bool {
    let one = leaves.len() == 1 && leaves[0].reason == LeafReason::Standard;
    if one {
        assert_eq!((leaves[0].range.clone(), leaves[0].depth), (0..keys, 0));
    }
    one
}

fn spread(count: u64) -> Vec<u64> {
    (0..count)
        .map(|value| value.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 3)
        .collect()
}

#[test]
fn a_block_below_at_and_above_the_size_is_sorted_as_documented() {
    let keys = spread(1_000);
    for (max_keys, expected) in [(0, false), (999, false), (1_000, true), (1_001, true)] {
        let (stats, leaves) = sort(&keys, &settings(max_keys, false));
        assert_eq!(standard(&leaves, keys.len()), expected, "{max_keys}");
        if expected {
            assert_eq!(stats, BlockStats::default());
        } else {
            assert!(stats.splits > 0, "{max_keys}");
        }
    }
    assert!(LeafReason::Standard.needs_sort());
}

#[test]
fn off_the_block_is_sorted_as_before() {
    let keys = spread(2_000);
    let before = sort(&keys, &settings(0, false));
    // A size below the block changes nothing either.
    assert_eq!(sort(&keys, &settings(1_999, false)), before);
    assert!(!before
        .1
        .iter()
        .any(|leaf| leaf.reason == LeafReason::Standard));
}

#[test]
fn at_most_one_key_keeps_its_reason() {
    for keys in [vec![], vec![42_u64]] {
        assert_eq!(standard_leaf(&keys, &settings(usize::MAX, false)), None);
        let (_, leaves) = sort(&keys, &settings(usize::MAX, false));
        assert_eq!(leaves.len(), 1);
        assert_eq!(leaves[0].reason, LeafReason::AtMostOneKey);
    }
    assert_eq!(
        standard_leaf(&[2_u64, 1], &settings(2, false)),
        Some(LeafReason::Standard)
    );
    assert_eq!(standard_leaf(&[2_u64, 1], &settings(1, false)), None);
}

#[test]
fn the_size_comes_before_the_presortedness_check_and_the_node_checks() {
    let ascending: Vec<u64> = (0..100).collect();
    let descending: Vec<u64> = ascending.iter().rev().copied().collect();
    let constant = vec![7_u64; 100];
    let small = vec![3_u64, 1, 2];
    for keys in [&ascending, &descending, &constant, &small] {
        let (_, leaves) = sort(keys, &settings(100, true));
        assert!(standard(&leaves, keys.len()), "{keys:?}");
    }
    // Above the size the other checks decide as before.
    let (_, leaves) = sort(&descending, &settings(99, true));
    assert_eq!(leaves[0].reason, LeafReason::Reversed);
}

#[test]
fn floats_keep_their_bits() {
    let keys = [
        f64::NAN,
        -0.0,
        0.0,
        f64::from_bits(0x7FF0_0000_0000_0001),
        f64::NEG_INFINITY,
        1.5,
        -f64::NAN,
        0.0,
        -0.0,
        f64::INFINITY,
    ];
    let (_, leaves) = sort(&keys, &settings(keys.len(), false));
    assert!(standard(&leaves, keys.len()));
}
