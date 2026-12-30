//! Checks the sequential recursion of a block (METHOD.md, Sections 7 and 8, R07, R08, R14).
//!
//! `crates/ralps-bench/tests/recursion_skew.rs` runs it on the generated distributions.

use std::num::NonZeroUsize;

use ralps_core::{
    check_sorted, sort_block, BlockLeaf, BlockSettings, BlockStats, CostModel, Fallback,
    LeafReason, MemoryBudget, SortKey, SortParameters,
};

const FALLBACK: Fallback = Fallback {
    sample_keys: 64,
    quantile_bins: 16,
    digit_bits: 4,
};

fn settings(parameters: SortParameters, fallback: Option<Fallback>) -> BlockSettings {
    BlockSettings {
        config: parameters.validate().unwrap(),
        model: CostModel {
            workers: NonZeroUsize::new(64).unwrap(),
            ..CostModel::default()
        },
        overdecomposition: NonZeroUsize::new(2).unwrap(),
        tolerance_percent: 10,
        fallback,
        budget: MemoryBudget::Unlimited,
        detect_presorted: false,
        standard_max_keys: 0,
        sampled_splitters: false,
    }
}

fn parameters(intervals: usize, small: usize, chunk: usize, max_depth: usize) -> SortParameters {
    SortParameters {
        grid_intervals: intervals,
        small_node_keys: small,
        chunk_keys: chunk,
        max_depth,
    }
}

/// Sort `keys`, check the output with the oracle, and check the leaves against the totals.
fn sort<K: SortKey>(keys: &[K], settings: &BlockSettings) -> (BlockStats, Vec<BlockLeaf>) {
    let mut sorted = keys.to_vec();
    let mut leaves = Vec::new();
    let stats = sort_block(&mut sorted, settings, |leaf| leaves.push(leaf)).unwrap();
    assert_eq!(check_sorted(keys, &sorted), Ok(()), "{keys:?}");
    let mut end = 0;
    let mut copied = 0;
    for leaf in &leaves {
        assert_eq!(leaf.range.start, end);
        // R08: the recursion never visits an empty bin.
        assert!(!leaf.range.is_empty() || keys.is_empty());
        end = leaf.range.end;
        // A leaf at an odd depth ends in the scratch array, so its keys are copied once.
        copied += leaf.range.len() * (leaf.depth % 2);
        assert!(leaf.depth <= settings.config.max_depth());
    }
    assert_eq!(end, keys.len());
    assert_eq!(stats.copied_keys, copied);
    assert!(leaves.len() <= keys.len().max(1));
    assert!(stats.splits < leaves.len());
    (stats, leaves)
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
fn every_small_input_is_sorted() {
    // Every sequence of up to 6 keys over 5 values, with nodes split down to 3 keys.
    let mut splits = [0; 2];
    for (index, fallback) in [None, Some(FALLBACK)].into_iter().enumerate() {
        let settings = settings(parameters(2, 2, 2, 8), fallback);
        for length in 0..=6_u32 {
            for code in 0..5_usize.pow(length) {
                let digit = |place| code / 5_usize.pow(place) % 5;
                let integers: Vec<i32> = (0..length)
                    .map(|place| [i32::MIN, -1, 0, 1, i32::MAX][digit(place)])
                    .collect();
                splits[index] += sort(&integers, &settings).0.splits;
                let floats: Vec<f32> = (0..length)
                    .map(|place| [-f32::NAN, -0.0, 0.0, 1.5, f32::INFINITY][digit(place)])
                    .collect();
                splits[index] += sort(&floats, &settings).0.splits;
            }
        }
    }
    assert!(splits.iter().all(|&splits| splits > 1_000), "{splits:?}");
}

#[test]
fn every_key_type_is_sorted_through_both_buffers() {
    fn check<K: SortKey>(key: impl Fn(u64) -> K) {
        let keys: Vec<K> = random_values(3, 20_000).into_iter().map(key).collect();
        let mut depths = Vec::new();
        for fallback in [None, Some(FALLBACK)] {
            let settings = settings(parameters(4, 32, 1_000, 8), fallback);
            let (stats, leaves) = sort(&keys, &settings);
            assert!(stats.splits > 1);
            assert!(leaves.iter().any(|leaf| leaf.depth >= 2));
            depths.extend(leaves.iter().map(|leaf| leaf.depth));
        }
        // Leaves at even and odd depths exist, so both buffers hold some of them. With the fallback, every
        // leaf can be at the same depth.
        assert!(depths.iter().any(|depth| depth % 2 == 0));
        assert!(depths.iter().any(|depth| depth % 2 == 1));
    }
    check(|bits| bits as u32);
    check(|bits| bits);
    check(|bits| bits as i32);
    check(|bits| bits as i64);
    // Any bits are a valid float: these include NaNs, both signs and every exponent.
    check(|bits| f32::from_bits(bits as u32));
    check(f64::from_bits);
}

#[test]
fn chunks_do_not_change_the_recursion() {
    let keys = random_values(4, 10_000);
    let run = |chunk| {
        sort(
            &keys,
            &settings(parameters(8, 64, chunk, 6), Some(FALLBACK)),
        )
    };
    let one_chunk = run(10_000);
    for chunk in [8, 333, 9_999] {
        assert_eq!(run(chunk), one_chunk, "{chunk}");
    }
}

#[test]
fn blocks_that_cannot_be_split_are_one_leaf() {
    let base = settings(parameters(4, 16, 64, 8), Some(FALLBACK));
    let only_leaf = |keys: &[u64], settings: &BlockSettings| {
        let (stats, leaves) = sort(keys, settings);
        assert_eq!(stats, BlockStats::default());
        assert_eq!(leaves.len(), 1);
        assert_eq!(leaves[0].depth, 0);
        leaves[0].reason
    };
    let many = random_values(5, 1_000);
    assert_eq!(only_leaf(&[], &base), LeafReason::AtMostOneKey);
    assert_eq!(only_leaf(&[3], &base), LeafReason::AtMostOneKey);
    assert_eq!(only_leaf(&[3; 100], &base), LeafReason::Constant);
    assert_eq!(only_leaf(&many[..16], &base), LeafReason::Small);
    let adjacent: Vec<u64> = (0..100).map(|index| 7 + index % 2).collect();
    assert_eq!(only_leaf(&adjacent, &base), LeafReason::NoProgress);
    let no_depth = settings(parameters(4, 16, 64, 0), Some(FALLBACK));
    assert_eq!(only_leaf(&many, &no_depth), LeafReason::DepthLimit);
    // One worker never gains from a split, and an invalid model refuses every split.
    let mut other = base;
    other.model.workers = NonZeroUsize::MIN;
    assert_eq!(only_leaf(&many, &other), LeafReason::NotProfitable);
    other = base;
    other.model.movement = f64::NAN;
    assert_eq!(only_leaf(&many, &other), LeafReason::NotProfitable);
}

#[test]
fn the_budget_decides_between_the_recursion_and_one_leaf() {
    let keys = random_values(6, 5_000);
    for fallback in [None, Some(FALLBACK)] {
        let mut settings = settings(parameters(4, 16, 64, 8), fallback);
        let total = settings
            .memory_plan::<u64>(keys.len())
            .unwrap()
            .total_bytes();
        settings.budget = MemoryBudget::Bytes(total);
        assert!(sort(&keys, &settings).0.splits > 0);
        settings.budget = MemoryBudget::Bytes(total - 1);
        let (stats, leaves) = sort(&keys, &settings);
        assert_eq!(stats, BlockStats::default());
        assert_eq!(leaves[0].reason, LeafReason::MemoryBudget);
        // Constant and small blocks need no scratch.
        settings.budget = MemoryBudget::Bytes(0);
        let reason = |keys: &[u64]| sort(keys, &settings).1[0].reason;
        assert_eq!(reason(&[9; 500]), LeafReason::Constant);
        assert_eq!(reason(&keys[..16]), LeafReason::Small);
    }
}

#[test]
fn the_memory_plan_covers_the_largest_grid() {
    // 7 x (2 x 4 - 1) = 49 union cells.
    let base = settings(parameters(4, 16, 64, 8), None);
    let bytes = |fallback| {
        let settings = BlockSettings { fallback, ..base };
        let plan = settings.memory_plan::<u64>(1_000);
        plan.map(|plan| plan.metadata_bytes())
    };
    let cells = |cells| {
        let plan = ralps_core::MemoryPlan::<u64>::new(1_000, &base.config, cells);
        plan.map(|plan| plan.metadata_bytes())
    };
    let fallback = |quantile_bins, digit_bits| {
        Some(Fallback {
            sample_keys: 64,
            quantile_bins,
            digit_bits,
        })
    };
    assert_eq!(bytes(None), cells(49));
    assert_eq!(bytes(fallback(16, 4)), cells(49));
    assert_eq!(bytes(fallback(100, 4)), cells(107));
    assert_eq!(bytes(fallback(16, 6)), cells(71));
    // The digit is clamped to 16 bits, as in the radix candidates.
    assert_eq!(bytes(fallback(16, 99)), cells(65_536 + 7));
    assert_eq!(bytes(fallback(usize::MAX, 4)), None);
    // A plan that does not fit in memory sizes makes the block one leaf.
    let keys = random_values(7, 1_000);
    let settings = BlockSettings {
        fallback: fallback(usize::MAX, 4),
        ..base
    };
    assert_eq!(sort(&keys, &settings).1[0].reason, LeafReason::MemoryBudget);
}

#[test]
fn the_fallback_splits_a_cluster_that_the_grids_refuse() {
    let mut keys: Vec<u64> = random_values(8, 10_000)
        .into_iter()
        .map(|value| (1 << 41) + value % (1 << 20))
        .collect();
    keys[0] = 1;
    keys[9_999] = u64::MAX;
    let parameters = parameters(4, 64, 1_000, 8);
    let (stats, leaves) = sort(&keys, &settings(parameters, None));
    assert_eq!(stats.splits, 0);
    assert_eq!(leaves[0].reason, LeafReason::NotProfitable);
    let (stats, leaves) = sort(&keys, &settings(parameters, Some(FALLBACK)));
    assert!(stats.splits > 1);
    // The overload limit is floor(1.1 x ceil(10,000 / 128)) = 86 keys.
    assert!(leaves.iter().all(|leaf| leaf.range.len() <= 86));
}

#[test]
fn the_radix_grid_splits_a_cluster_without_the_quantiles() {
    // The cluster is inside one linear cell of width 2^62 and one geometric cell. A digit of 12 bits
    // has cells of width 2^52, so it cuts the cluster into 16 cells.
    let mut keys: Vec<u64> = random_values(9, 10_000)
        .into_iter()
        .map(|value| (1 << 62) + (1 << 60) + value % (1 << 56))
        .collect();
    keys[0] = 1;
    keys[9_999] = u64::MAX;
    let parameters = parameters(4, 64, 1_000, 8);
    let radix = Fallback {
        quantile_bins: 0,
        digit_bits: 12,
        ..FALLBACK
    };
    assert_eq!(sort(&keys, &settings(parameters, None)).0.splits, 0);
    assert!(sort(&keys, &settings(parameters, Some(radix))).0.splits > 1);
}
