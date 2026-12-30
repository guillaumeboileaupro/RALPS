//! Checks that the optimized scalar searches of P08.3 give the results of the bisection they replaced (P08.4).
//!
//! Every count of the recursion compares the cell of each key with a bisection of the stored boundaries of its
//! region. The output, the leaves and the totals of this checked recursion must then equal those of
//! `ralps_core::sort_block`, of `ralps_cpu::sort_block` and of the reference sort. A future vector search must pass
//! the same test. This test is here because `ralps-core` must not depend on the generators.

mod common;

use std::cell::{Cell, RefCell};
use std::num::NonZeroUsize;
use std::sync::Mutex;

use common::bits;
use ralps_bench::{Distribution, GeneratedKey, InputSpec, Mode, Order};
use ralps_core::{
    open_block, reference_sort, sort_block, sort_single_leaf, BlockGrid, BlockLeaf, BlockNode,
    BlockSettings, BlockStats, Bounds, Buffers, ContractViolation, CostModel, Fallback, Histogram,
    MemoryBudget, NodeSteps, Sequential, SortConfig, SortKey, SortParameters, TargetLoad,
};
use ralps_cpu::CpuPool;

const COUNT: usize = 20_000;

fn settings(grid_intervals: usize) -> BlockSettings {
    let parameters = SortParameters {
        grid_intervals,
        small_node_keys: 256,
        chunk_keys: 4_096,
        max_depth: 8,
    };
    BlockSettings {
        config: parameters.validate().unwrap(),
        model: CostModel {
            workers: NonZeroUsize::new(4).unwrap(),
            ..CostModel::default()
        },
        overdecomposition: NonZeroUsize::new(4).unwrap(),
        tolerance_percent: 10,
        fallback: Some(Fallback {
            sample_keys: 512,
            quantile_bins: 64,
            digit_bits: 6,
        }),
        budget: MemoryBudget::Unlimited,
        detect_presorted: false,
        standard_max_keys: 0,
        sampled_splitters: false,
    }
}

/// The cell search before P08.3: a bisection of the boundaries of the region of the key.
fn bisected_cell<K: SortKey>(grid: &BlockGrid<K>, key: K) -> usize {
    let region = key.region();
    let boundaries = grid.region(region).unwrap().interior();
    let below = boundaries.partition_point(|boundary| boundary.total_order(&key).is_le());
    grid.region_cells(region).start + below
}

/// Steps of one thread that compare every searched cell with the bisection.
#[derive(Default)]
struct CheckedSteps {
    /// Keys searched in a region grid with an index, and without one.
    indexed: Cell<usize>,
    bisected: Cell<usize>,
}

impl NodeSteps for CheckedSteps {
    fn count<K: SortKey>(
        &self,
        grid: &BlockGrid<K>,
        keys: &[K],
        config: &SortConfig,
    ) -> Result<(Vec<Histogram>, Vec<u64>), ContractViolation> {
        for &key in keys {
            assert_eq!(grid.cell_of(key), Ok(bisected_cell(grid, key)), "{key:?}");
            let has_index = grid.region(key.region()).unwrap().index_bytes() > 0;
            let searches = if has_index {
                &self.indexed
            } else {
                &self.bisected
            };
            searches.set(searches.get() + 1);
        }
        Sequential.count(grid, keys, config)
    }
}

struct CheckedRecursion<'a> {
    settings: &'a BlockSettings,
    target: TargetLoad,
    steps: CheckedSteps,
    leaves: RefCell<Vec<BlockLeaf>>,
    stats: RefCell<BlockStats>,
}

impl CheckedRecursion<'_> {
    /// The recursion of `BlockNode::sort`, with the checked steps.
    fn sort<K: SortKey>(
        &self,
        mut node: BlockNode<'_, K>,
        bounds: Option<Bounds<K>>,
    ) -> Result<(), ContractViolation> {
        match node.split(bounds, self.settings, &self.target, &self.steps)? {
            Err(reason) => {
                let mut stats = self.stats.borrow_mut();
                node.finish(reason, &mut stats, &mut |leaf| {
                    self.leaves.borrow_mut().push(leaf);
                })
            }
            Ok(bins) => {
                self.stats.borrow_mut().splits += 1;
                node.into_children()
                    .for_each_child(bins.positions(), |child| self.sort(child, None))
            }
        }
    }
}

/// Searches of one input, with and without an index.
#[derive(Debug, Default, Clone, Copy)]
struct Searches {
    indexed: usize,
    bisected: usize,
}

/// Sort `keys` with the checked recursion and both backends, and compare everything. Return the searches.
fn check<K: SortKey>(keys: &[K], settings: &BlockSettings, pool: &CpuPool, name: &str) -> Searches {
    let recursion = CheckedRecursion {
        settings,
        target: settings.target(keys.len()),
        steps: CheckedSteps::default(),
        leaves: RefCell::default(),
        stats: RefCell::default(),
    };
    let mut checked = keys.to_vec();
    let bounds = Bounds::of(&checked);
    match open_block(&checked, &bounds, settings, || {
        settings.memory_plan(keys.len())
    }) {
        Ok(mut scratch) => {
            let buffers = Buffers::new(&mut checked, &mut scratch).unwrap();
            recursion
                .sort(BlockNode::root(buffers), Some(bounds))
                .unwrap();
        }
        Err(reason) => recursion
            .leaves
            .borrow_mut()
            .push(sort_single_leaf(&mut checked, reason)),
    }

    let mut expected = keys.to_vec();
    reference_sort(&mut expected);
    assert_eq!(bits(&checked), bits(&expected), "{name}");

    let mut sequential = keys.to_vec();
    let mut leaves = Vec::new();
    let stats = sort_block(&mut sequential, settings, |leaf| leaves.push(leaf)).unwrap();
    assert_eq!(bits(&sequential), bits(&expected), "{name}");
    assert_eq!(leaves, *recursion.leaves.borrow(), "{name}");
    assert_eq!(stats, *recursion.stats.borrow(), "{name}");

    let mut parallel = keys.to_vec();
    let parallel_leaves = Mutex::new(Vec::new());
    let parallel_stats = ralps_cpu::sort_block(pool, &mut parallel, settings, |leaf| {
        parallel_leaves.lock().unwrap().push(leaf);
    })
    .unwrap();
    let mut parallel_leaves = parallel_leaves.into_inner().unwrap();
    parallel_leaves.sort_by_key(|leaf| leaf.range.start);
    assert_eq!(bits(&parallel), bits(&expected), "{name}");
    assert_eq!(parallel_leaves, leaves, "{name}");
    assert_eq!(parallel_stats, stats, "{name}");

    Searches {
        indexed: recursion.steps.indexed.get(),
        bisected: recursion.steps.bisected.get(),
    }
}

fn inputs<K: GeneratedKey>(low: K, high: K, large: K) -> Vec<(String, Vec<K>)> {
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
    let distributions = [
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
        Distribution::Pareto {
            minimum: 1.0,
            shape: 1.0,
        },
        Distribution::Zipf {
            ranks: 1_000_000,
            exponent: 1.0,
        },
        Distribution::Multimodal { modes },
        Distribution::Duplicates {
            values: vec![low, large, high],
        },
        Distribution::Constant { key: large },
        Distribution::Clusters {
            ranges: vec![(low, low), (large, large), (large, high)],
        },
    ];
    let mut inputs = Vec::new();
    for distribution in distributions {
        for order in [Order::Generated, Order::Descending] {
            let spec = InputSpec {
                distribution: distribution.clone(),
                order,
                count: COUNT,
                seed: 23,
            };
            let name = format!("{:?} {order:?}", spec.distribution);
            inputs.push((name, spec.build().unwrap().keys().to_vec()));
        }
    }
    inputs
}

/// Check every input with a large grid and a small one, whose index is less precise. Regions with a few cells
/// have no index.
fn check_all<K: GeneratedKey>(low: K, high: K, large: K) {
    let pool = CpuPool::new(NonZeroUsize::new(3).unwrap()).unwrap();
    let mut total = Searches::default();
    for (name, keys) in inputs(low, high, large) {
        for grid_intervals in [256, 16] {
            let searches = check(&keys, &settings(grid_intervals), &pool, &name);
            total.indexed += searches.indexed;
            total.bisected += searches.bisected;
        }
    }
    // Both searches were compared with the bisection on many keys.
    assert!(total.indexed > 100 * COUNT, "{total:?}");
    assert!(total.bisected > COUNT, "{total:?}");
}

#[test]
fn unsigned_keys_give_the_results_of_the_bisection() {
    check_all(0_u32, u32::MAX, 1_000_000);
    check_all(0_u64, u64::MAX, 1_000_000);
}

#[test]
fn signed_keys_give_the_results_of_the_bisection() {
    check_all(i32::MIN, i32::MAX, 1_000_000);
    check_all(i64::MIN, i64::MAX, 1_000_000);
}

#[test]
fn float_keys_give_the_results_of_the_bisection() {
    check_all(f32::MIN, f32::MAX, 1e6);
    check_all(f64::MIN, f64::MAX, 1e6);
}
