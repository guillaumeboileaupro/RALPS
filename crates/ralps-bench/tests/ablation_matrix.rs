//! The matched ablations of P11.3: one recursion, five grids with the cells of the union grid. No timing is checked.

use std::num::NonZeroUsize;

use ralps_bench::{
    ablation_sort, check_output, matrix_distributions, prefix_bits, time_ablation, AblationConfig,
    AblationError, AblationSorter, GeneratedKey, GridVariant, InputSpec, Order, MATRIX_ORDERS,
};
use ralps_core::{
    reference_sort, BlockSettings, CostModel, MemoryBudget, SortConfig, SortKey, SortParameters,
};

fn config() -> SortConfig {
    SortParameters {
        grid_intervals: 16,
        small_node_keys: 256,
        chunk_keys: 4_096,
        max_depth: 8,
    }
    .validate()
    .unwrap()
}

fn settings() -> BlockSettings {
    BlockSettings {
        config: config(),
        model: CostModel {
            workers: NonZeroUsize::new(8).unwrap(),
            ..CostModel::default()
        },
        overdecomposition: NonZeroUsize::new(4).unwrap(),
        tolerance_percent: 10,
        fallback: None,
        budget: MemoryBudget::Unlimited,
        detect_presorted: false,
        standard_max_keys: 0,
        sampled_splitters: false,
    }
}

fn input<K: GeneratedKey>(
    distribution: ralps_bench::Distribution<K>,
    order: Order,
    count: usize,
) -> Vec<K> {
    let spec = InputSpec {
        distribution,
        order,
        count,
        seed: 42,
    };
    spec.build().unwrap().keys().to_vec()
}

fn every_variant_sorts<K: GeneratedKey + SortKey>(low: K, high: K, large: K) {
    let config = AblationConfig::new(&config()).unwrap();
    for (name, distribution) in matrix_distributions(low, high, large) {
        for order in MATRIX_ORDERS {
            for count in [0, 1, 2, 257, 20_000] {
                let keys = input(distribution.clone(), order, count);
                let mut expected = keys.clone();
                reference_sort(&mut expected);
                for variant in GridVariant::ALL {
                    let mut output = keys.clone();
                    let stats = ablation_sort(&mut output, variant, &config).unwrap();
                    let failure = check_output(&keys, &expected, &output);
                    assert_eq!(
                        failure,
                        Ok(()),
                        "{variant} on {name}, {order:?}, {count} keys"
                    );
                    assert!(
                        stats.leaves >= 1 && stats.depth <= 8,
                        "{variant} on {name}: {stats:?}"
                    );
                    assert!(stats.largest_sorted_leaf <= count);
                }
            }
        }
    }
}

#[test]
fn every_variant_gives_the_reference_output() {
    every_variant_sorts(0_u64, u64::MAX, 1_000_000);
    every_variant_sorts(i32::MIN, i32::MAX, 1_000);
    every_variant_sorts(-f64::MAX, f64::MAX, 1e6);
}

#[test]
fn special_floats_are_sorted_by_every_variant() {
    let config = AblationConfig::new(&config()).unwrap();
    let specials = [
        f64::NAN,
        -f64::NAN,
        -0.0,
        0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE,
        5e-324,
    ];
    let mut keys: Vec<f64> = (0..3_000)
        .map(|index| f64::from(index) * 0.37 - 400.0)
        .collect();
    for (index, special) in specials.iter().enumerate() {
        keys.extend(std::iter::repeat_n(*special, 100 + index));
    }
    let mut expected = keys.clone();
    reference_sort(&mut expected);
    for variant in GridVariant::ALL {
        let mut output = keys.clone();
        ablation_sort(&mut output, variant, &config).unwrap();
        assert_eq!(check_output(&keys, &expected, &output), Ok(()), "{variant}");
    }
}

#[test]
fn the_variants_have_the_cells_of_the_union_grid() {
    let config = AblationConfig::new(&config()).unwrap();
    let keys = input(
        ralps_bench::Distribution::Uniform {
            low: 0_u64,
            high: u64::MAX,
        },
        Order::Generated,
        100_000,
    );
    for variant in GridVariant::ALL {
        let stats = ablation_sort(&mut keys.clone(), variant, &config).unwrap();
        assert!(stats.splits > 0, "{variant}");
        // Each split counts its cells and those of the union grid of the same node.
        let ratio = stats.cells as f64 / stats.union_cells as f64;
        assert!((1.0..=1.04).contains(&ratio), "{variant}: {stats:?}");
        // 31 cells per split node: 2B - 1 with B = 16.
        assert!(
            stats.union_cells <= 31 * stats.splits,
            "{variant}: {stats:?}"
        );
        assert!(
            stats.moved_keys >= 2 * keys.len(),
            "{variant}: the root scatter moves every key twice"
        );
    }
    // The union grid alone matches itself exactly.
    let union = ablation_sort(&mut keys.clone(), GridVariant::Union, &config).unwrap();
    assert_eq!(union.cells, union.union_cells);
}

#[test]
fn leaves_follow_the_rules_of_the_core() {
    let config = AblationConfig::new(&config()).unwrap();
    for variant in GridVariant::ALL {
        // Constant keys: one leaf, no sort.
        let stats = ablation_sort(&mut vec![7_u64; 10_000], variant, &config).unwrap();
        assert_eq!(
            (
                stats.splits,
                stats.leaves,
                stats.largest_sorted_leaf,
                stats.moved_keys
            ),
            (0, 1, 0, 0)
        );
        // A small node is one sorted leaf.
        let mut small: Vec<u64> = (0..256).rev().collect();
        let stats = ablation_sort(&mut small, variant, &config).unwrap();
        assert_eq!(
            (stats.splits, stats.leaves, stats.largest_sorted_leaf),
            (0, 1, 256)
        );
        assert!(small.windows(2).all(|pair| pair[0] < pair[1]));
        // An empty block is one leaf.
        assert_eq!(
            ablation_sort::<u64>(&mut [], variant, &config)
                .unwrap()
                .leaves,
            1
        );
    }
    // Two values, one rare: the sample of the sampled splitters misses it on most nodes, the union grid does not.
    let mut keys = vec![1_u64; 50_000];
    keys.extend([u64::MAX; 3]);
    let union = ablation_sort(&mut keys.clone(), GridVariant::Union, &config).unwrap();
    assert_eq!(
        (union.splits, union.stalled, union.largest_sorted_leaf),
        (1, 0, 0)
    );
    let sampled = ablation_sort(&mut keys.clone(), GridVariant::Sampled, &config).unwrap();
    assert_eq!(sampled.stalled, 1, "{sampled:?}");
    assert_eq!(sampled.largest_sorted_leaf, keys.len());
}

#[test]
fn the_wide_grids_need_room_for_2b_minus_1_intervals() {
    let tight = SortParameters {
        grid_intervals: 16,
        small_node_keys: 16,
        chunk_keys: 4_096,
        max_depth: 8,
    }
    .validate()
    .unwrap();
    assert!(AblationConfig::new(&tight).is_err());
    // 2B - 1 = 31 keys is the smallest node threshold that leaves room.
    let room = SortParameters {
        grid_intervals: 16,
        small_node_keys: 31,
        chunk_keys: 4_096,
        max_depth: 8,
    };
    assert!(AblationConfig::new(&room.validate().unwrap()).is_ok());
    let below = SortParameters {
        small_node_keys: 30,
        ..room
    };
    assert!(AblationConfig::new(&below.validate().unwrap()).is_err());
    let mut settings = settings();
    settings.config = tight;
    let error = time_ablation(
        &[1_u64, 2],
        &settings,
        &[AblationSorter::Reference],
        0,
        1,
        1,
    )
    .unwrap_err();
    assert!(matches!(error, AblationError::Config(_)));
}

#[test]
fn time_ablation_checks_and_times_every_sorter() {
    let keys = input(
        ralps_bench::Distribution::Uniform {
            low: 0_u64,
            high: u64::MAX,
        },
        Order::Generated,
        30_000,
    );
    let mut sorters = vec![AblationSorter::Reference, AblationSorter::Ralps];
    sorters.extend(GridVariant::ALL.map(AblationSorter::Grid));
    let results = time_ablation(&keys, &settings(), &sorters, 2, 3, 9).unwrap();
    let names: Vec<_> = results
        .iter()
        .map(|result| result.sorter_name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "std",
            "ralps",
            "union",
            "linear",
            "geometric",
            "sampled-splitters",
            "prefix"
        ]
    );
    for result in &results {
        assert_eq!(result.elapsed_ns.len(), 3, "{}", result.sorter_name);
        let grid = !matches!(result.sorter_name.as_str(), "std" | "ralps");
        assert_eq!(result.stats.is_some(), grid, "{}", result.sorter_name);
        assert_eq!(result.ralps_splits.is_some(), result.sorter_name == "ralps");
    }
    assert!(results[1].ralps_splits.unwrap() > 0);
    // Every sorter gets the unsorted input in every round: the sampled splitters of a sorted input differ.
    let config = AblationConfig::new(&config()).unwrap();
    for (result, variant) in results[2..].iter().zip(GridVariant::ALL) {
        let direct = ablation_sort(&mut keys.clone(), variant, &config).unwrap();
        assert_eq!(result.stats, Some(direct), "{variant}");
    }
    let mut sorted = keys.clone();
    reference_sort(&mut sorted);
    let on_sorted = ablation_sort(&mut sorted, GridVariant::Sampled, &config).unwrap();
    assert_ne!(results[5].stats, Some(on_sorted));
    // No measured repetition: no time, but the outputs are still checked.
    let none = time_ablation(&keys, &settings(), &sorters, 1, 0, 9).unwrap();
    assert!(none.iter().all(|result| result.elapsed_ns.is_empty()));
}

#[test]
fn the_prefix_digit_covers_the_cells() {
    let cases = [
        (0, 1),
        (1, 1),
        (2, 1),
        (3, 2),
        (4, 2),
        (5, 3),
        (31, 5),
        (32, 5),
        (33, 6),
        (511, 9),
        (512, 9),
    ];
    for (cells, bits) in cases {
        assert_eq!(prefix_bits(cells), bits, "{cells} cells");
    }
    // The widest digit of the radix grid.
    assert_eq!(prefix_bits(1 << 20), 16);
    assert_eq!(prefix_bits(usize::MAX), 16);
}

#[test]
fn the_grids_differ_where_the_keys_are_skewed() {
    let config = AblationConfig::new(&config()).unwrap();
    let keys = input(
        ralps_bench::Distribution::LogUniform {
            low: 1_u64,
            high: u64::MAX,
        },
        Order::Generated,
        100_000,
    );
    let run = |variant| ablation_sort(&mut keys.clone(), variant, &config).unwrap();
    let (linear, geometric) = (run(GridVariant::Linear), run(GridVariant::Geometric));
    // Linear cells put most log-uniform keys in the first cells, so the recursion goes deeper.
    assert!(geometric.depth < linear.depth, "{geometric:?} {linear:?}");
    assert!(
        geometric.moved_keys < linear.moved_keys,
        "{geometric:?} {linear:?}"
    );
}

#[test]
fn a_scatter_moves_each_key_twice() {
    let config = AblationConfig::new(&config()).unwrap();
    // Two values: the root splits once into two constant children.
    let mut keys = vec![0_u64; 1_000];
    keys.extend([u64::MAX; 1_000]);
    for variant in GridVariant::ALL {
        let stats = ablation_sort(&mut keys.clone(), variant, &config).unwrap();
        assert_eq!(
            (stats.splits, stats.leaves, stats.depth),
            (1, 2, 1),
            "{variant}"
        );
        assert_eq!(stats.moved_keys, 4_000, "{variant}");
    }
}
