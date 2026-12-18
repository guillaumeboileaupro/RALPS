//! Checks the leaf reasons of a node, the no-progress cases and termination (METHOD.md, Section 7,
//! R08, Lemmas 5 and 6).

use std::num::NonZeroUsize;

use ralps_core::{
    check_node, check_sorted, choose_split, quantile_candidates, radix_candidates, reference_sort,
    sample_keys, scatter, BlockGrid, Bounds, CostModel, Histogram, LeafReason, Partition,
    SortConfig, SortKey, SortParameters, TargetLoad, WorkerOffsets,
};

fn config(small_node_keys: usize, max_depth: usize) -> SortConfig {
    let parameters = SortParameters {
        grid_intervals: 4,
        small_node_keys,
        chunk_keys: 64,
        max_depth,
    };
    parameters.validate().unwrap()
}

fn eight_workers() -> CostModel {
    CostModel {
        workers: NonZeroUsize::new(8).unwrap(),
        ..CostModel::default()
    }
}

#[test]
fn leaf_reasons_are_checked_in_order() {
    let reason = |keys: &[u32], depth, small, max_depth| {
        check_node(
            &Bounds::of(keys),
            keys.len(),
            depth,
            &config(small, max_depth),
        )
    };
    let many: Vec<u32> = (0..100).collect();
    assert_eq!(reason(&[], 0, 4, 8), Some(LeafReason::AtMostOneKey));
    assert_eq!(reason(&[7], 9, 4, 8), Some(LeafReason::AtMostOneKey));
    // A constant node is not sorted, even when it is small or at the depth limit.
    assert_eq!(reason(&[5; 3], 8, 4, 8), Some(LeafReason::Constant));
    assert_eq!(reason(&[5; 100], 0, 4, 8), Some(LeafReason::Constant));
    assert_eq!(reason(&many[..4], 8, 4, 8), Some(LeafReason::Small));
    assert_eq!(reason(&many, 8, 4, 8), Some(LeafReason::DepthLimit));
    assert_eq!(reason(&many, 9, 4, 8), Some(LeafReason::DepthLimit));
    assert_eq!(reason(&many, 0, 4, 0), Some(LeafReason::DepthLimit));
    assert_eq!(reason(&many, 7, 4, 8), None);
    assert_eq!(reason(&many[..5], 0, 4, 8), None);
}

#[test]
fn constant_means_equal_bits() {
    let reason = |keys: &[f64]| check_node(&Bounds::of(keys), keys.len(), 0, &config(4, 8));
    let nan = |payload: u64| f64::from_bits(0x7ff8_0000_0000_0000 | payload);
    assert_eq!(reason(&[nan(3); 9]), Some(LeafReason::Constant));
    assert_eq!(reason(&[-0.0; 9]), Some(LeafReason::Constant));
    assert_eq!(reason(&[f64::NEG_INFINITY; 9]), Some(LeafReason::Constant));
    let zeros = [-0.0, 0.0, -0.0, 0.0, 0.0, -0.0];
    assert_eq!(reason(&zeros), None);
    let payloads = [nan(1), nan(2), nan(1), nan(2), nan(2)];
    assert_eq!(reason(&payloads), None);
    assert_eq!(reason(&[-nan(1), nan(1), -nan(1), nan(1), nan(1)]), None);
    assert!(!LeafReason::AtMostOneKey.needs_sort());
    assert!(!LeafReason::Constant.needs_sort());
    for reason in [
        LeafReason::Small,
        LeafReason::DepthLimit,
        LeafReason::NoProgress,
        LeafReason::NotProfitable,
    ] {
        assert!(reason.needs_sort());
    }
}

/// Every candidate of the recursion: the union cells, their coalescing, and quantile and radix grids
/// with their own exact counts.
fn candidates<K: SortKey>(keys: &[K], config: &SortConfig) -> Vec<(BlockGrid<K>, Partition)> {
    let bounds = Bounds::of(keys);
    let union = BlockGrid::union(&bounds, config);
    let counts = Histogram::count(&union, keys).unwrap();
    let workers = NonZeroUsize::new(8).unwrap();
    let target = TargetLoad::new(keys.len() as u64, workers, workers, 10);
    let mut candidates = vec![
        (union.clone(), Partition::cells(counts.counts())),
        (
            union.clone(),
            Partition::coalesce(counts.counts(), &target).unwrap(),
        ),
    ];
    let quantiles = quantile_candidates(&sample_keys(keys, 64), 16);
    for boundaries in [quantiles, radix_candidates(&bounds, 4)] {
        let grid = BlockGrid::from_candidates(&bounds, &boundaries);
        let counts = Histogram::count(&grid, keys).unwrap();
        candidates.push((grid, Partition::cells(counts.counts())));
    }
    candidates
}

#[test]
fn nodes_without_an_interior_boundary_make_no_progress() {
    fn check<K: SortKey>(keys: &[K]) {
        // Repeat the keys so that the node is not small.
        let keys = &keys.repeat(4)[..];
        let config = config(4, 8);
        assert_eq!(check_node(&Bounds::of(keys), keys.len(), 0, &config), None);
        let partitions: Vec<Partition> = candidates(keys, &config)
            .into_iter()
            .map(|(_, partition)| partition)
            .collect();
        for partition in &partitions {
            assert_eq!(partition.bin_count(), 1, "{keys:?} {partition:?}");
        }
        let result = choose_split(&eight_workers(), &partitions);
        assert_eq!(
            result.map(|(index, _)| index),
            Err(LeafReason::NoProgress),
            "{keys:?}"
        );
    }
    // Lemma 7: two adjacent integers have no interior candidate.
    check(&[5_u32, 6, 6, 5, 5]);
    check(&[u64::MAX - 1, u64::MAX, u64::MAX]);
    check(&[-2_i64, -1, -2, -1]);
    check(&[i32::MAX - 1, i32::MAX, i32::MAX]);
    // -1 and 0 are adjacent but in two regions, so they make progress.
    let regions = Bounds::of(&[-1_i64, 0]);
    assert_eq!(BlockGrid::union(&regions, &config(4, 8)).cell_count(), 2);
    // Lemma 6: the two zeros, or NaNs with adjacent payloads, are one region without an interior
    // boundary.
    check(&[-0.0_f64, 0.0, 0.0, -0.0]);
    check(&[-0.0_f32, 0.0, -0.0]);
    let nan = |payload: u32| f32::from_bits(0x7fc0_0000 | payload);
    check(&[nan(1), nan(2), nan(2), nan(1)]);
}

#[test]
fn a_split_without_savings_is_not_profitable() {
    let counts = [512, 512];
    let halves = Partition::cells(&counts);
    let alone = CostModel::default();
    assert_eq!(
        choose_split(&alone, std::slice::from_ref(&halves)).map(|(index, _)| index),
        Err(LeafReason::NotProfitable)
    );
    assert_eq!(choose_split(&eight_workers(), &[halves]).unwrap().0, 0);
    assert_eq!(
        choose_split(&eight_workers(), &[]),
        Err(LeafReason::NoProgress)
    );
    let single = Partition::cells(&[1_024]);
    let both = [single.clone(), Partition::cells(&counts)];
    assert_eq!(
        choose_split(&eight_workers(), &[single]),
        Err(LeafReason::NoProgress)
    );
    // One candidate that makes progress is enough for the reason to be the cost.
    let reason = choose_split(&alone, &both).map(|(index, _)| index);
    assert_eq!(reason, Err(LeafReason::NotProfitable));
}

/// One node of the test recursion: its depth, its number of keys and, for a leaf, its reason.
struct Node {
    depth: usize,
    keys: usize,
    leaf: Option<LeafReason>,
}

/// Test recursion with the guards. It sorts in place with a temporary buffer per split. It is not the
/// recursion of the crate, which uses the buffers of P05.
fn process<K: SortKey>(keys: &mut [K], depth: usize, config: &SortConfig, nodes: &mut Vec<Node>) {
    let bounds = Bounds::of(keys);
    let reason = check_node(&bounds, keys.len(), depth, config).map_or_else(
        || {
            let all = candidates(keys, config);
            let partitions: Vec<Partition> =
                all.iter().map(|(_, partition)| partition.clone()).collect();
            choose_split(&eight_workers(), &partitions).map(|(index, _)| all[index].clone())
        },
        Err,
    );
    let (grid, partition) = match reason {
        Err(reason) => {
            if reason.needs_sort() {
                reference_sort(keys);
            } else {
                // A leaf that is not sorted must already be sorted.
                assert!(keys
                    .windows(2)
                    .all(|pair| pair[0].total_order(&pair[1]).is_le()));
            }
            nodes.push(Node {
                depth,
                keys: keys.len(),
                leaf: Some(reason),
            });
            return;
        }
        Ok(choice) => choice,
    };
    nodes.push(Node {
        depth,
        keys: keys.len(),
        leaf: None,
    });
    let bin_of = |key: K| partition.bin_of_cell(grid.cell_of(key)?);
    let row = partition
        .group(Histogram::count(&grid, keys).unwrap().counts())
        .unwrap();
    let offsets = WorkerOffsets::new(partition.bin_count(), &[row], &[keys.len()]).unwrap();
    let mut output = keys.to_vec();
    scatter(&[&*keys], &offsets, bin_of, &mut output).unwrap();
    keys.copy_from_slice(&output);
    for bin in 0..partition.bin_count() {
        let range = offsets.bins().range(bin).unwrap();
        // R08: recurse only into nonempty bins, and every child is smaller than its parent.
        if !range.is_empty() {
            assert!(range.len() < keys.len());
            process(&mut keys[range], depth + 1, config, nodes);
        }
    }
}

/// Sort `keys` with the test recursion and check the result, Lemma 5 and the constant leaves.
fn check_recursion<K: SortKey>(keys: &[K], max_depth: usize) -> Vec<Node> {
    let config = config(16, max_depth);
    let mut sorted = keys.to_vec();
    let mut nodes = Vec::new();
    process(&mut sorted, 0, &config, &mut nodes);
    assert_eq!(check_sorted(keys, &sorted), Ok(()));
    let count = keys.len().max(1);
    assert!(
        nodes.len() < 2 * count,
        "Lemma 5 (b): {} nodes",
        nodes.len()
    );
    let leaves = nodes.iter().filter(|node| node.leaf.is_some()).count();
    assert!(leaves <= count);
    let depth = nodes.iter().map(|node| node.depth).max().unwrap();
    assert!(
        depth <= max_depth.min(count - 1),
        "Lemma 5 (a): depth {depth}"
    );
    nodes
}

fn has_leaf(nodes: &[Node], reason: LeafReason) -> bool {
    nodes.iter().any(|node| node.leaf == Some(reason))
}

#[test]
fn adversarial_inputs_terminate_within_the_lemma_bounds() {
    // Example C of docs/research/11-worked-examples.md: identical keys return at once.
    let nodes = check_recursion(&[42_u64; 20_000], 8);
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].leaf, Some(LeafReason::Constant));
    // Half distinct keys below 10^6 and half copies of 10^12: the copies become a constant child.
    // The score cannot see that a constant child costs nothing to sort, so copies mixed with a few
    // distinct keys may stay in one leaf that is sorted.
    let mut mixed: Vec<u64> = (0..10_000_u64).map(|i| i * 7_919 % 1_000_003).collect();
    mixed.extend([1_000_000_000_000; 10_000]);
    let nodes = check_recursion(&mixed, 8);
    let constant = |node: &Node| node.leaf == Some(LeafReason::Constant) && node.keys == 10_000;
    assert!(nodes.iter().any(constant));
    // Two adjacent values, the two zeros and adjacent NaN payloads make no progress.
    let two: Vec<u32> = (0..5_000).map(|i| 7 + i % 2).collect();
    assert!(has_leaf(&check_recursion(&two, 8), LeafReason::NoProgress));
    let zeros: Vec<f32> = (0..5_000)
        .map(|i| if i % 3 == 0 { -0.0 } else { 0.0 })
        .collect();
    assert!(has_leaf(
        &check_recursion(&zeros, 8),
        LeafReason::NoProgress
    ));
    let nan = |payload: u64| f64::from_bits(0x7ff8_0000_0000_0000 | payload);
    let payloads: Vec<f64> = (0..5_000).map(|i| nan(1 + i % 2)).collect();
    assert!(has_leaf(
        &check_recursion(&payloads, 8),
        LeafReason::NoProgress
    ));
    // A geometric sequence keeps splitting, so the depth limit stops it.
    let geometric: Vec<u64> = (0..64).flat_map(|shift| [1_u64 << shift; 100]).collect();
    let nodes = check_recursion(&geometric, 3);
    assert!(has_leaf(&nodes, LeafReason::DepthLimit) || has_leaf(&nodes, LeafReason::Constant));
    // Every key distinct, every key equal but one, and tiny inputs.
    check_recursion(&(0..20_000_i32).rev().collect::<Vec<_>>(), 8);
    let mut outlier = vec![-1.5_f64; 4_999];
    outlier.push(f64::MAX);
    check_recursion(&outlier, 8);
    check_recursion::<u32>(&[], 8);
    check_recursion(&[3_i64], 0);
    check_recursion(&[3_i64, 1], 0);
}

#[test]
fn small_and_depth_limited_leaves_are_sorted() {
    let keys: Vec<u32> = (0..10_000).map(|i| i * 7_919 % 10_007).collect();
    let nodes = check_recursion(&keys, 1);
    assert!(nodes
        .iter()
        .filter(|node| node.depth == 1)
        .all(|node| node.leaf.is_some()));
    assert!(has_leaf(&nodes, LeafReason::DepthLimit) || has_leaf(&nodes, LeafReason::Small));
    let nodes = check_recursion(&keys, 0);
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].leaf, Some(LeafReason::DepthLimit));
}
