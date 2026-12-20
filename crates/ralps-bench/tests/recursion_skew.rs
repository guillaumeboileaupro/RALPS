//! Runs a complete test recursion on skewed and adversarial inputs (METHOD.md, Section 7, R07, R08,
//! R14).
//!
//! This test is here because `ralps-core` must not depend on the generators. The recursion is a
//! sequential test driver. It is not the recursion of a backend.

mod common;

use std::num::NonZeroUsize;
use std::ops::Range;

use common::bits;
use ralps_bench::{Distribution, GeneratedKey, InputSpec, Mode, Order};
use ralps_core::{
    check_node, choose_split, max_union_cells, quantile_candidates, radix_candidates,
    reference_sort, reserve_scratch, sample_keys, scatter, BlockGrid, Bounds, Buffer, Buffers,
    CostModel, Histogram, Leaf, LeafReason, MemoryBudget, MemoryPlan, Partition, SortConfig,
    SortKey, SortParameters, TargetLoad, WorkerOffsets,
};

const COUNT: usize = 40_000;
const WORKERS: usize = 8;
const MAX_DEPTH: usize = 8;
const SAMPLE: usize = 64;
const KINDS: [Candidates; 2] = [Candidates::Grids, Candidates::GridsAndFallback];

/// Which candidates compete at each node.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Candidates {
    /// The union grid, its linear and geometric marginals, and its coalesced cells.
    Grids,
    /// The same, with the quantile and radix grids.
    GridsAndFallback,
}

fn config() -> SortConfig {
    let parameters = SortParameters {
        grid_intervals: 16,
        small_node_keys: 256,
        chunk_keys: 4_096,
        max_depth: MAX_DEPTH,
    };
    parameters.validate().unwrap()
}

fn target(keys: usize) -> TargetLoad {
    let workers = NonZeroUsize::new(WORKERS).unwrap();
    TargetLoad::new(keys as u64, workers, NonZeroUsize::new(4).unwrap(), 10)
}

/// Grids and partitions that compete for one node. Every grid is counted exactly.
fn candidates<K: SortKey>(
    keys: &[K],
    bounds: &Bounds<K>,
    kind: Candidates,
) -> (Vec<BlockGrid<K>>, Vec<Partition>) {
    let config = config();
    let union = BlockGrid::union(bounds, &config);
    let counts = Histogram::count(&union, keys).unwrap();
    let nested = |coarse| Partition::nested(counts.counts(), &union, &coarse).unwrap();
    let mut partitions = vec![
        Partition::cells(counts.counts()),
        nested(BlockGrid::linear(bounds, &config)),
        nested(BlockGrid::geometric(bounds, &config)),
        Partition::coalesce(counts.counts(), &target(keys.len())).unwrap(),
    ];
    let mut grids = vec![union; partitions.len()];
    if kind == Candidates::GridsAndFallback {
        let quantiles = quantile_candidates(&sample_keys(keys, SAMPLE), 16);
        for boundaries in [quantiles, radix_candidates(bounds, 4)] {
            let grid = BlockGrid::from_candidates(bounds, &boundaries);
            let counts = Histogram::count(&grid, keys).unwrap();
            partitions.push(Partition::cells(counts.counts()));
            grids.push(grid);
        }
    }
    (grids, partitions)
}

/// One leaf of the recursion.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SkewLeaf {
    keys: usize,
    depth: usize,
    reason: LeafReason,
    distinct: usize,
    /// Number of copies of the most frequent key.
    most_copies: usize,
}

#[derive(Default)]
struct Trace {
    leaves: Vec<SkewLeaf>,
    positions: Vec<Leaf>,
    splits: usize,
}

impl Trace {
    fn depth(&self) -> usize {
        self.leaves.iter().map(|leaf| leaf.depth).max().unwrap()
    }

    /// Leaves above the overload limit of the root that the leaf sort must handle. Each is one
    /// sequential task, so it limits the balance.
    fn overloaded(&self) -> Vec<SkewLeaf> {
        let overloaded = |leaf: &&SkewLeaf| {
            leaf.reason.needs_sort() && target(COUNT).is_overloaded(leaf.keys as u64)
        };
        self.leaves.iter().filter(overloaded).copied().collect()
    }
}

fn process<K: SortKey>(
    buffers: &mut Buffers<'_, K>,
    range: Range<usize>,
    depth: usize,
    kind: Candidates,
    trace: &mut Trace,
) {
    let config = config();
    let model = CostModel {
        workers: NonZeroUsize::new(WORKERS).unwrap(),
        ..CostModel::default()
    };
    let buffer = Buffer::at_depth(depth);
    let keys = buffers.keys_mut(buffer, range.clone()).unwrap();
    let bounds = Bounds::of(keys);
    let choice = match check_node(&bounds, keys.len(), depth, &config) {
        Some(reason) => Err(reason),
        None => {
            let (mut grids, mut partitions) = candidates(keys, &bounds, kind);
            let choice = choose_split(&model, &partitions);
            // With these settings a split costs at most 2.46 m, and a leaf sort of more than 1,375
            // keys at least 10.4 m. A node of that size is thus refused only if each candidate
            // leaves at least 3/4 of its keys in one bin.
            if choice.is_err() && target(COUNT).is_overloaded(keys.len() as u64) {
                for partition in &partitions {
                    let largest = partition.counts().iter().copied().max().unwrap();
                    assert!(largest as usize * 4 >= keys.len() * 3, "{partition:?}");
                }
            }
            choice.map(|(index, _)| (grids.swap_remove(index), partitions.swap_remove(index)))
        }
    };
    let (grid, partition) = match choice {
        Ok(choice) => choice,
        Err(reason) => {
            if reason.needs_sort() {
                reference_sort(keys);
            }
            let copies = keys.chunk_by(|left, right| left.total_order(right).is_eq());
            trace.leaves.push(SkewLeaf {
                keys: keys.len(),
                depth,
                reason,
                distinct: copies.clone().count(),
                most_copies: copies.map(<[K]>::len).max().unwrap_or(0),
            });
            trace.positions.push(Leaf { range, buffer });
            return;
        }
    };
    assert!(grid.cell_count() <= max_union_cells(&config).unwrap());
    trace.splits += 1;
    let (source, output) = buffers.scatter_pair(buffer, range.clone()).unwrap();
    let chunks: Vec<&[K]> = source.chunks(config.chunk_keys()).collect();
    let rows: Vec<Vec<u64>> = chunks
        .iter()
        .map(|chunk| Histogram::count(&grid, chunk).unwrap())
        .map(|row| partition.group(row.counts()).unwrap())
        .collect();
    let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
    let offsets = WorkerOffsets::new(partition.bin_count(), &rows, &lengths).unwrap();
    let bin_of = |key: K| partition.bin_of_cell(grid.cell_of(key)?);
    scatter(&chunks, &offsets, bin_of, output).unwrap();
    for bin in 0..partition.bin_count() {
        let child = offsets.bins().range(bin).unwrap();
        if !child.is_empty() {
            // R08: every child is smaller than its parent.
            assert!(child.len() < range.len());
            let child = range.start + child.start..range.start + child.end;
            process(buffers, child, depth + 1, kind, trace);
        }
    }
}

/// Sort `keys` with the recursion. Check the output bits, the cover of the leaves and Lemma 5.
fn sort<K: SortKey>(keys: &[K], kind: Candidates, name: &str) -> Trace {
    let config = config();
    let plan =
        MemoryPlan::<K>::new(keys.len(), &config, max_union_cells(&config).unwrap()).unwrap();
    let mut primary = keys.to_vec();
    let mut scratch = reserve_scratch(&plan, MemoryBudget::Unlimited, keys[0]).unwrap();
    let mut buffers = Buffers::new(&mut primary, &mut scratch).unwrap();
    let mut trace = Trace::default();
    process(&mut buffers, 0..keys.len(), 0, kind, &mut trace);
    buffers.reconcile(&trace.positions).unwrap();
    let mut expected = keys.to_vec();
    reference_sort(&mut expected);
    assert_eq!(bits(&primary), bits(&expected), "{name} {kind:?}");
    assert!(trace.depth() <= plan.depth_bound(), "{name} {kind:?}");
    assert!(trace.leaves.len() <= keys.len(), "{name} {kind:?}");
    assert!(trace.splits < trace.leaves.len(), "{name} {kind:?}");
    trace
}

fn generate<K: GeneratedKey>(distribution: Distribution<K>, order: Order) -> (String, Vec<K>) {
    let spec = InputSpec {
        distribution,
        order,
        count: COUNT,
        seed: 11,
    };
    let name = format!("{:?} {order:?}", spec.distribution);
    (name, spec.build().unwrap().keys().to_vec())
}

/// Distributions without a hot key: no overloaded leaf is left to sort.
fn check_smooth<K: GeneratedKey>(low: K, high: K, large: K) {
    let modes = vec![
        Mode {
            mean: 1e3,
            deviation: 1e2,
            weight: 1.0,
        },
        Mode {
            mean: 1e9,
            deviation: 1e6,
            weight: 0.5,
        },
    ];
    for distribution in [
        Distribution::Uniform { low, high },
        Distribution::LogUniform { low: large, high },
        Distribution::Normal {
            mean: 0.0,
            deviation: 1e8,
        },
        Distribution::LogNormal {
            log_mean: 10.0,
            log_deviation: 2.0,
        },
        Distribution::Exponential { mean: 1e6 },
        Distribution::Multimodal { modes },
    ] {
        let (name, keys) = generate(distribution, Order::Generated);
        for kind in KINDS {
            let trace = sort(&keys, kind, &name);
            assert!(trace.splits > 0, "{name} {kind:?}");
            assert_eq!(trace.overloaded(), [], "{name} {kind:?}");
        }
    }
}

/// Distributions with hot keys: an overloaded leaf that is sorted holds two adjacent keys or mostly
/// copies of one key.
fn check_hot<K: GeneratedKey>(low: K, high: K, large: K) {
    let zipf = |exponent| Distribution::Zipf {
        ranks: 1_000_000,
        exponent,
    };
    let clusters = Distribution::Clusters {
        ranges: vec![(low, low), (large, large), (large, high)],
    };
    for (distribution, order) in [
        (zipf(1.0), Order::Generated),
        (zipf(1.5), Order::Generated),
        (zipf(1.5), Order::Ascending),
        (zipf(1.5), Order::Descending),
        (
            Distribution::Pareto {
                minimum: 1.0,
                shape: 1.0,
            },
            Order::Generated,
        ),
        (
            Distribution::Duplicates {
                values: vec![low, large, high],
            },
            Order::Generated,
        ),
        (clusters.clone(), Order::Generated),
        (clusters, Order::Descending),
    ] {
        let (name, keys) = generate(distribution, order);
        for kind in KINDS {
            let trace = sort(&keys, kind, &name);
            assert!(trace.splits > 0, "{name} {kind:?}");
            for leaf in trace.overloaded() {
                let hot = leaf.distinct == 2 || leaf.most_copies * 4 >= leaf.keys * 3;
                assert!(hot, "{name} {kind:?} {leaf:?}");
            }
        }
    }
}

#[test]
fn smooth_integer_distributions_are_balanced() {
    check_smooth(0, u32::MAX, 1_000_000);
    check_smooth(i64::MIN, i64::MAX, 1_000_000);
}

#[test]
fn smooth_float_distributions_are_balanced() {
    check_smooth(f32::MIN, f32::MAX, 1e6);
    check_smooth(f64::MIN, f64::MAX, 1e6);
}

#[test]
fn hot_keys_explain_every_overloaded_integer_leaf() {
    check_hot(0, u64::MAX, 1_000_000);
    check_hot(i32::MIN, i32::MAX, 1_000_000);
}

#[test]
fn hot_keys_explain_every_overloaded_float_leaf() {
    check_hot(f32::MIN, f32::MAX, 1e6);
    check_hot(f64::MIN, f64::MAX, 1e6);
}

#[test]
fn identical_keys_are_never_sorted_but_one_outlier_is_not_worth_a_split() {
    for kind in KINDS {
        let (name, mut keys) = generate(Distribution::Constant { key: 42_u64 }, Order::Generated);
        let trace = sort(&keys, kind, &name);
        assert_eq!(trace.splits, 0);
        assert_eq!(trace.leaves[0].reason, LeafReason::Constant);
        // Example C of docs/research/11-worked-examples.md: a split would leave a constant child that
        // is free, but the score counts it as a leaf sort. It sorts the whole block instead.
        keys[COUNT / 2] = 7;
        let trace = sort(&keys, kind, "one outlier");
        assert_eq!(trace.leaves.len(), 1);
        assert_eq!(trace.leaves[0].reason, LeafReason::NotProfitable);
        // Two adjacent keys have no boundary between them (Lemma 6).
        for (index, key) in keys.iter_mut().enumerate() {
            *key = 42 + (index % 2) as u64;
        }
        let trace = sort(&keys, kind, "two adjacent keys");
        assert_eq!(trace.leaves.len(), 1);
        assert_eq!(trace.leaves[0].reason, LeafReason::NoProgress);
    }
}

/// Check a cluster that every cell of the grids hides, then the same cluster with a decoy at each
/// position that the sample reads.
fn check_hidden_cluster<K: SortKey>(mut keys: Vec<K>, decoy: K, name: &str) {
    // The grids alone leave the cluster in one cell, so no split pays.
    let trace = sort(&keys, Candidates::Grids, name);
    assert_eq!(trace.leaves.len(), 1, "{name}");
    assert_eq!(trace.leaves[0].reason, LeafReason::NotProfitable, "{name}");
    // The quantiles follow the keys, so they split the cluster.
    let trace = sort(&keys, Candidates::GridsAndFallback, name);
    assert!(trace.splits > 0, "{name}");
    assert_eq!(trace.overloaded(), [], "{name}");
    // The sample positions are fixed, so an adversary can hide the cluster from the quantiles too. The
    // block is still sorted, but as one sequential leaf.
    for index in 0..SAMPLE {
        keys[index * COUNT / SAMPLE] = decoy;
    }
    assert!(sample_keys(&keys, SAMPLE)
        .iter()
        .all(|key| key.total_order(&decoy).is_eq()));
    let trace = sort(&keys, Candidates::GridsAndFallback, name);
    assert_eq!(trace.leaves.len(), 1, "{name}");
    assert_eq!(trace.leaves[0].reason, LeafReason::NotProfitable, "{name}");
    assert_eq!(trace.overloaded().len(), 1, "{name}");
}

#[test]
fn quantiles_split_a_hidden_cluster_until_the_sample_is_attacked() {
    let low = 1_u64 << 41;
    let cluster = Distribution::Uniform {
        low,
        high: low + (1 << 20),
    };
    let (_, mut keys) = generate(cluster, Order::Generated);
    keys[1] = 1;
    keys[COUNT - 1] = u64::MAX;
    check_hidden_cluster(keys, 1, "u64 cluster");

    let cluster = Distribution::Uniform {
        low: 1.5_f64,
        high: 1.5 + 1e-9,
    };
    let (_, mut keys) = generate(cluster, Order::Generated);
    let nan = f64::from_bits(0x7ff8_0000_0000_0001);
    let special = [
        -nan,
        f64::NEG_INFINITY,
        f64::MIN,
        -0.0,
        0.0,
        f64::from_bits(1),
        f64::MAX,
        f64::INFINITY,
        nan,
    ];
    keys[1..=special.len()].copy_from_slice(&special);
    check_hidden_cluster(keys, f64::INFINITY, "f64 cluster");
}

#[test]
fn nested_clusters_reach_the_depth_limit_without_the_quantiles() {
    // Each level puts 20% of the remaining keys in the lower half of its range, and the rest in the top
    // 1/32, which is inside the last cell of a grid of 16 intervals.
    let mut keys = Vec::with_capacity(COUNT);
    let mut width = u64::MAX;
    let mut remaining = COUNT;
    let mut level = 0;
    while keys.len() < COUNT {
        let count = if level < 10 { remaining / 5 } else { remaining };
        let uniform = Distribution::Uniform {
            low: u64::MAX - width,
            high: u64::MAX - width / 2,
        };
        let spec = InputSpec {
            distribution: uniform,
            order: Order::Generated,
            count,
            seed: level,
        };
        keys.extend_from_slice(spec.build().unwrap().keys());
        remaining -= count;
        width /= 32;
        level += 1;
    }
    let trace = sort(&keys, Candidates::Grids, "nested clusters");
    assert_eq!(trace.depth(), MAX_DEPTH);
    let overloaded = trace.overloaded();
    assert_eq!(overloaded.len(), 1);
    assert_eq!(overloaded[0].reason, LeafReason::DepthLimit);
    // About 0.8^8 of the keys are left when the depth limit stops the recursion.
    assert!(
        (6_700..6_800).contains(&overloaded[0].keys),
        "{overloaded:?}"
    );
    // The quantiles follow the keys instead of the key range.
    let trace = sort(&keys, Candidates::GridsAndFallback, "nested clusters");
    assert!(trace.depth() < MAX_DEPTH);
    assert_eq!(trace.overloaded(), []);
}
