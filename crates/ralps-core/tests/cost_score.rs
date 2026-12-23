//! Checks the target load and the uncalibrated cost score (METHOD.md, Sections 5 and 7, R07 and R08).

use std::num::NonZeroUsize;

use ralps_core::{CostModel, TargetLoad};

fn nonzero(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).unwrap()
}

fn workers(count: usize) -> CostModel {
    CostModel {
        workers: nonzero(count),
        ..CostModel::default()
    }
}

#[test]
fn worked_example_refines_the_two_overloaded_bins() {
    // Example B of docs/research/11-worked-examples.md, also computed by experiments/models.py.
    let target = TargetLoad::new(1_000_000, nonzero(8), nonzero(1), 10);
    assert_eq!((target.target(), target.limit()), (125_000, 137_500));
    let counts = [
        50_000, 80_000, 70_000, 480_000, 170_000, 60_000, 50_000, 40_000,
    ];
    let overloaded: Vec<usize> = (0..counts.len())
        .filter(|&bin| target.is_overloaded(counts[bin]))
        .collect();
    assert_eq!(overloaded, [3, 4]);
    // The refined 480k bin of the example has children of at most 110k, so none is overloaded.
    for child in [110_000, 80_000, 90_000, 85_000] {
        assert!(!target.is_overloaded(child));
    }
}

#[test]
fn target_rounds_up_and_the_limit_rounds_down() {
    let target = |keys, workers, factor, tolerance| {
        TargetLoad::new(keys, nonzero(workers), nonzero(factor), tolerance)
    };
    assert_eq!(target(10, 3, 1, 0).target(), 4);
    assert_eq!(target(12, 3, 2, 0).target(), 2);
    assert_eq!(target(13, 3, 2, 0).target(), 3);
    let at = target(1_000_000, 8, 1, 10);
    assert!(!at.is_overloaded(137_500));
    assert!(at.is_overloaded(137_501));
    let exact = target(400, 8, 1, 0);
    assert!(!exact.is_overloaded(50));
    assert!(exact.is_overloaded(51));
    // 50 * 1.01 = 50.5, so 51 keys are overloaded.
    assert_eq!(target(400, 8, 1, 1).limit(), 50);
    let empty = target(0, 4, 4, 50);
    assert_eq!((empty.target(), empty.limit()), (0, 0));
    assert!(!empty.is_overloaded(0));
    assert!(empty.is_overloaded(1));
}

#[test]
fn extreme_values_do_not_overflow() {
    let target = TargetLoad::new(u64::MAX, nonzero(usize::MAX), nonzero(usize::MAX), u32::MAX);
    assert_eq!(target.target(), 1);
    // floor((100 + 4,294,967,295) / 100).
    assert_eq!(target.limit(), 42_949_673);
    assert!(!target.is_overloaded(42_949_673));
    assert!(target.is_overloaded(u64::MAX));
    let single = TargetLoad::new(u64::MAX, nonzero(1), nonzero(1), u32::MAX);
    assert_eq!(single.target(), u64::MAX);
    assert!(!single.is_overloaded(u64::MAX));
    assert!(single.limit() > u128::from(u64::MAX));
}

#[test]
fn leaf_and_split_costs_follow_their_formulas() {
    let model = CostModel::default();
    assert_eq!(model.leaf(0), 0.0);
    assert_eq!(model.leaf(1), 0.0);
    assert_eq!(model.leaf(2), 2.0);
    assert_eq!(model.leaf(8), 24.0);
    assert_eq!(model.leaf(1_024), 10_240.0);
    // Two searches of log2(4) = 2 comparisons per key, four accesses per key and four cells.
    assert_eq!(model.split(8, 4), 2.0 * 8.0 * 2.0 + 4.0 * 8.0 + 4.0);
    assert_eq!(model.split(8, 1), 4.0 * 8.0 + 1.0);
    assert_eq!(model.split(8, 0), 4.0 * 8.0);
    let weighted = CostModel {
        comparison: 3.0,
        search: 0.5,
        movement: 2.0,
        cell: 10.0,
        ..model
    };
    assert_eq!(weighted.leaf(8), 72.0);
    assert_eq!(weighted.split(8, 4), 0.5 * 32.0 + 2.0 * 32.0 + 40.0);
}

#[test]
fn a_balanced_split_is_accepted_only_with_enough_workers() {
    let counts = [512, 512];
    let alone = workers(1).estimate(&counts);
    assert_eq!(
        (alone.before, alone.after, alone.cost),
        (10_240.0, 9_216.0, 6_146.0)
    );
    assert_eq!(alone.savings(), 1_024.0);
    assert!(!alone.accepts());
    let eight = workers(8).estimate(&counts);
    // The largest child, 512 * 9 = 4,608, is longer than 9,216 / 8.
    assert_eq!((eight.after, eight.cost), (4_608.0, 6_146.0 / 8.0));
    assert!(eight.accepts());
    assert_eq!(eight.predicted(), 6_146.0 / 8.0 + 4_608.0);
}

#[test]
fn splits_without_progress_or_savings_are_rejected() {
    let model = workers(8);
    for counts in [vec![1_024], vec![0, 1_024, 0], vec![], vec![0, 0]] {
        let estimate = model.estimate(&counts);
        assert!(!estimate.makes_progress(), "{counts:?}");
        assert!(!estimate.accepts(), "{counts:?}");
    }
    // One key split off saves about log2(1,024) comparisons, much less than the cost.
    let skewed = model.estimate(&[1_023, 1]);
    assert!(skewed.makes_progress());
    assert!(skewed.savings() > 0.0 && skewed.savings() < skewed.cost);
    assert!(!skewed.accepts());
    assert_eq!(model.estimate(&[0, 512, 0, 512, 0]).nonempty_bins, 2);
}

#[test]
fn invalid_coefficients_and_infinite_estimates_reject_the_split() {
    let valid = workers(8);
    assert!(valid.is_valid());
    assert!(valid.estimate(&[512, 512]).accepts());
    for counts in [vec![512, 512], vec![1, 1], vec![2, 0, 2]] {
        for value in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -1.0,
            -f64::MIN_POSITIVE,
        ] {
            let models = [
                CostModel {
                    comparison: value,
                    ..valid
                },
                CostModel {
                    search: value,
                    ..valid
                },
                CostModel {
                    movement: value,
                    ..valid
                },
                CostModel {
                    cell: value,
                    ..valid
                },
            ];
            for model in models {
                assert!(!model.is_valid(), "{model:?}");
                assert!(!model.estimate(&counts).accepts(), "{model:?} {counts:?}");
            }
        }
    }
    // An infinite leaf cost would make the savings infinite while the cost stays finite.
    let infinite_leaf = CostModel {
        comparison: f64::INFINITY,
        ..valid
    };
    let estimate = infinite_leaf.estimate(&[1, 1]);
    assert_eq!(estimate.before, f64::INFINITY);
    assert!(!estimate.accepts());
    // Finite coefficients can still overflow to an infinite estimate.
    let huge = CostModel {
        comparison: f64::MAX,
        ..valid
    };
    assert!(huge.is_valid());
    let estimate = huge.estimate(&[512, 512]);
    assert_eq!(estimate.before, f64::INFINITY);
    assert!(!estimate.accepts());
    // Zero is a valid coefficient.
    assert!(CostModel {
        cell: 0.0,
        movement: 0.0,
        ..valid
    }
    .is_valid());
}

#[test]
fn the_predicted_time_ranks_balanced_candidates_first() {
    let model = workers(8);
    let balanced = model.estimate(&[256, 256, 256, 256]);
    let halves = model.estimate(&[512, 512]);
    let skewed = model.estimate(&[1_023, 1]);
    assert!(balanced.predicted() < halves.predicted());
    assert!(halves.predicted() < skewed.predicted());
    assert_eq!(balanced.predicted(), 8_196.0 / 8.0 + 2_048.0);
}

#[test]
fn one_worker_never_splits_with_the_default_coefficients() {
    // An even split into B bins saves m log2 B comparisons but costs 2 m log2 B searches, 4m key
    // accesses and B cells (METHOD.md, corollary of Lemma 9).
    for exponent in [10, 16, 24] {
        let keys = 1_u64 << exponent;
        for bins in [2, 4, 16, 256] {
            let counts = vec![keys / bins; bins as usize];
            assert!(!workers(1).estimate(&counts).accepts(), "{keys} {bins}");
            let costly_leaves = CostModel {
                comparison: 10.0,
                ..workers(1)
            };
            assert!(costly_leaves.estimate(&counts).accepts(), "{keys} {bins}");
        }
    }
}

#[test]
fn only_nodes_above_the_overload_limit_keep_every_worker() {
    // Example B: the limit of the block is 137,500 keys.
    let block = TargetLoad::new(1_000_000, nonzero(8), nonzero(1), 10);
    let model = CostModel {
        comparison: 2.0,
        ..workers(8)
    };
    // The root and an overloaded bin are split by all the workers.
    assert_eq!(model.for_node(1_000_000, &block), model);
    assert_eq!(model.for_node(137_501, &block), model);
    // A node within the limit is one task on one worker. The other coefficients do not change.
    for keys in [137_500, 85_000, 2, 0] {
        let node = model.for_node(keys, &block);
        assert_eq!(
            node,
            CostModel {
                workers: nonzero(1),
                ..model
            }
        );
    }
}

#[test]
fn a_small_node_is_not_split_as_if_every_worker_helped() {
    let block = TargetLoad::new(1_000_000, nonzero(8), nonzero(1), 10);
    let model = workers(8);
    // Eight even bins of a node within the limit: the split pays only if 8 workers share its cost.
    let counts = [10_000; 8];
    assert!(model.estimate(&counts).accepts());
    assert!(!model.for_node(80_000, &block).estimate(&counts).accepts());
    // The same bins in an overloaded node keep the 8 workers.
    let counts = [20_000; 8];
    let node = model.for_node(160_000, &block);
    assert_eq!(node.estimate(&counts), model.estimate(&counts));
    assert!(node.estimate(&counts).accepts());
}
