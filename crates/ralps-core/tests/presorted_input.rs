//! Checks the presortedness check of a block (P13.1): an ascending block is one leaf that is not sorted
//! again, a descending block is one leaf that is reversed, and any other block is split as before.

use std::num::NonZeroUsize;

use ralps_core::{
    key_order, order_reason, presorted, presorted_leaf, presorted_leaf_by, reference_sort,
    sort_block, BlockLeaf, BlockSettings, CostModel, LeafReason, MemoryBudget, SortKey,
    SortParameters,
};

fn settings(detect_presorted: bool) -> BlockSettings {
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
        standard_max_keys: 0,
        sampled_splitters: false,
    }
}

/// Sort a copy with the recursion and check it bit for bit against `reference_sort`.
fn sort<K: SortKey>(keys: &[K], detect_presorted: bool) -> Vec<BlockLeaf> {
    let mut sorted = keys.to_vec();
    let mut leaves = Vec::new();
    sort_block(&mut sorted, &settings(detect_presorted), |leaf| {
        leaves.push(leaf)
    })
    .unwrap();
    let mut expected = keys.to_vec();
    reference_sort(&mut expected);
    let bits = |keys: &[K]| keys.iter().map(|key| key.key_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&sorted), bits(&expected), "{keys:?}");
    leaves
}

fn one_leaf(leaves: &[BlockLeaf], keys: usize) -> LeafReason {
    assert_eq!(leaves.len(), 1);
    assert_eq!((leaves[0].range.clone(), leaves[0].depth), (0..keys, 0));
    leaves[0].reason
}

fn ascending(count: u64) -> Vec<u64> {
    (0..count).map(|value| value * 3 + 1).collect()
}

#[test]
fn the_direction_of_a_block_is_found() {
    assert_eq!(presorted::<u64>(&[]), Some(LeafReason::Sorted));
    assert_eq!(presorted(&[7_u64]), Some(LeafReason::Sorted));
    assert_eq!(presorted(&[1_u64, 2, 2, 3]), Some(LeafReason::Sorted));
    assert_eq!(presorted(&[3_u64, 2, 2, 1]), Some(LeafReason::Reversed));
    assert_eq!(presorted(&[5_u64, 5, 5]), Some(LeafReason::Sorted));
    assert_eq!(presorted(&[1_u64, 3, 2]), None);
    assert_eq!(presorted(&[3_u64, 1, 2]), None);
    // An equal pair after a change of direction does not hide it.
    assert_eq!(presorted(&[2_u64, 2, 1, 1, 2]), None);
    // The last pair alone breaks the order.
    let mut keys = ascending(1_000);
    keys.swap(998, 999);
    assert_eq!(presorted(&keys), None);
}

#[test]
fn an_ascending_block_is_one_leaf_that_is_not_sorted_again() {
    let keys = ascending(1_000);
    assert_eq!(one_leaf(&sort(&keys, true), keys.len()), LeafReason::Sorted);
    assert!(!LeafReason::Sorted.needs_sort());
}

#[test]
fn a_descending_block_is_one_reversed_leaf() {
    let mut keys = ascending(1_000);
    keys.reverse();
    assert_eq!(
        one_leaf(&sort(&keys, true), keys.len()),
        LeafReason::Reversed
    );
    assert!(LeafReason::Reversed.needs_sort());
    // Runs of equal keys stay in place when the block is reversed.
    let runs: Vec<u32> = (0..900).map(|position| 1_000 - position / 3).collect();
    assert_eq!(
        one_leaf(&sort(&runs, true), runs.len()),
        LeafReason::Reversed
    );
}

#[test]
fn reversed_floats_have_the_bits_of_the_reference_sort() {
    // Signed zeros and NaNs of both signs and payloads are distinct keys under the total order.
    let mut keys = vec![
        f64::from_bits(0xfff8_0000_0000_0001),
        f64::NEG_INFINITY,
        -1.5,
        -0.0,
        0.0,
        f64::MIN_POSITIVE / 2.0,
        2.5,
        f64::INFINITY,
        f64::from_bits(0x7ff8_0000_0000_0001),
        f64::from_bits(0x7ff8_0000_0000_0002),
    ];
    keys.extend((0..100).map(|value| 3.0 + f64::from(value)));
    reference_sort(&mut keys);
    keys.reverse();
    assert_eq!(
        one_leaf(&sort(&keys, true), keys.len()),
        LeafReason::Reversed
    );
    let floats: Vec<f32> = (0..200).rev().map(|value| value as f32 - 100.0).collect();
    assert_eq!(
        one_leaf(&sort(&floats, true), floats.len()),
        LeafReason::Reversed
    );
}

#[test]
fn an_almost_ordered_block_is_split_as_before() {
    let mut keys = ascending(1_000);
    keys.swap(10, 11);
    let leaves = sort(&keys, true);
    assert!(leaves.len() > 1, "{leaves:?}");
    let mut reverse = ascending(1_000);
    reverse.reverse();
    reverse.swap(500, 501);
    assert!(sort(&reverse, true).len() > 1);
}

#[test]
fn without_the_check_an_ordered_block_is_split_as_before() {
    let keys = ascending(1_000);
    let leaves = sort(&keys, false);
    assert!(leaves.len() > 1, "{leaves:?}");
    assert!(leaves
        .iter()
        .all(|leaf| !matches!(leaf.reason, LeafReason::Sorted | LeafReason::Reversed)));
    let mut reverse = keys;
    reverse.reverse();
    assert!(sort(&reverse, false).len() > 1);
}

#[test]
fn the_checks_of_a_node_come_first() {
    // A constant block is constant, and a small ordered block is small, as before the check.
    assert_eq!(
        one_leaf(&sort(&[4_u64; 100], true), 100),
        LeafReason::Constant
    );
    assert_eq!(one_leaf(&sort(&[9_u64, 8, 7], true), 3), LeafReason::Small);
    assert_eq!(one_leaf(&sort(&[1_u64], true), 1), LeafReason::AtMostOneKey);
}

#[test]
fn the_leaf_of_an_ordered_block_is_found_before_its_bounds_only_above_a_small_node() {
    let on = settings(true);
    let small = on.config.small_node_keys();
    let keys = ascending(small as u64 + 1);
    assert_eq!(presorted_leaf(&keys, &on), Some(LeafReason::Sorted));
    assert_eq!(presorted_leaf(&keys[..small], &on), None);
    assert_eq!(presorted_leaf(&keys, &settings(false)), None);
    let mut reverse = keys.clone();
    reverse.reverse();
    assert_eq!(presorted_leaf(&reverse, &on), Some(LeafReason::Reversed));
    let mut unordered = keys.clone();
    unordered.swap(0, 1);
    assert_eq!(presorted_leaf(&unordered, &on), None);
    // A constant block keeps its reason, and an ascending block with distinct ends is sorted.
    assert_eq!(
        presorted_leaf(&[6_u64; 20], &on),
        Some(LeafReason::Constant)
    );
    let mut ends = vec![6_u64; 20];
    ends[19] = 7;
    assert_eq!(presorted_leaf(&ends, &on), Some(LeafReason::Sorted));
    // At a depth limit of 0 the block is a depth-limit leaf, as before.
    let parameters = SortParameters {
        grid_intervals: 4,
        small_node_keys: 8,
        chunk_keys: 64,
        max_depth: 0,
    };
    let flat = BlockSettings {
        config: parameters.validate().unwrap(),
        ..on
    };
    assert_eq!(presorted_leaf(&keys, &flat), None);
    assert_eq!(
        one_leaf(
            &{
                let mut leaves = Vec::new();
                let mut sorted = keys.clone();
                sort_block(&mut sorted, &flat, |leaf| leaves.push(leaf)).unwrap();
                leaves
            },
            keys.len()
        ),
        LeafReason::DepthLimit
    );
}

#[test]
fn the_order_of_a_block_gives_its_reason() {
    assert_eq!(key_order::<u64>(&[]), (true, true));
    assert_eq!(key_order(&[2_u64, 2]), (true, true));
    assert_eq!(key_order(&[1_u64, 2, 2]), (true, false));
    assert_eq!(key_order(&[2_u64, 2, 1]), (false, true));
    assert_eq!(key_order(&[1_u64, 3, 2, 4]), (false, false));
    assert_eq!(order_reason(true, true), Some(LeafReason::Sorted));
    assert_eq!(order_reason(true, false), Some(LeafReason::Sorted));
    assert_eq!(order_reason(false, true), Some(LeafReason::Reversed));
    assert_eq!(order_reason(false, false), None);
    // The order given by the caller decides, and it is not read for a small block.
    let on = settings(true);
    let keys = ascending(100);
    assert_eq!(
        presorted_leaf_by(&keys, &on, |_| (false, true)),
        Some(LeafReason::Reversed)
    );
    assert_eq!(presorted_leaf_by(&keys, &on, |_| (false, false)), None);
    assert_eq!(presorted_leaf_by(&keys[..8], &on, |_| unreachable!()), None);
}
