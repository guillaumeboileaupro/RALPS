//! Checks the parallel recursion of a block (METHOD.md, Section 12, R07, R10, R14).

use std::collections::HashSet;
use std::mem::size_of;
use std::num::NonZeroUsize;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use ralps_core::{
    check_sorted, BlockLeaf, BlockSettings, BlockStats, CostModel, Fallback, LeafReason,
    MemoryBudget, SortKey, SortParameters,
};
use ralps_cpu::{block_plan, sort_block, CpuPool};

const FALLBACK: Fallback = Fallback {
    sample_keys: 64,
    quantile_bins: 16,
    digit_bits: 4,
};

fn count(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).unwrap()
}

fn pool(workers: usize) -> CpuPool {
    CpuPool::new(count(workers)).unwrap()
}

/// Settings with `parts` as the number of parts of the target load.
fn settings(parts: usize, max_depth: usize, fallback: Option<Fallback>) -> BlockSettings {
    let parameters = SortParameters {
        grid_intervals: 4,
        small_node_keys: 32,
        chunk_keys: 500,
        max_depth,
    };
    BlockSettings {
        config: parameters.validate().unwrap(),
        model: CostModel {
            workers: count(parts),
            ..CostModel::default()
        },
        overdecomposition: NonZeroUsize::MIN,
        tolerance_percent: 10,
        fallback,
        budget: MemoryBudget::Unlimited,
        detect_presorted: false,
        standard_max_keys: 0,
        sampled_splitters: false,
    }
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

/// Sort on the pool. The leaves are returned in position order.
fn sort<K: SortKey>(
    pool: &CpuPool,
    keys: &[K],
    settings: &BlockSettings,
) -> (BlockStats, Vec<BlockLeaf>) {
    let mut sorted = keys.to_vec();
    let leaves = Mutex::new(Vec::new());
    let on_leaf = |leaf| leaves.lock().unwrap().push(leaf);
    let stats = sort_block(pool, &mut sorted, settings, on_leaf).unwrap();
    assert_eq!(check_sorted(keys, &sorted), Ok(()));
    let mut leaves = leaves.into_inner().unwrap();
    leaves.sort_by_key(|leaf| leaf.range.start);
    (stats, leaves)
}

fn sequential<K: SortKey>(keys: &[K], settings: &BlockSettings) -> (BlockStats, Vec<BlockLeaf>) {
    let mut leaves = Vec::new();
    let mut sorted = keys.to_vec();
    let on_leaf = |leaf| leaves.push(leaf);
    let stats = ralps_core::sort_block(&mut sorted, settings, on_leaf).unwrap();
    (stats, leaves)
}

#[test]
fn the_recursion_is_the_sequential_one_for_every_number_of_workers() {
    fn check<K: SortKey>(pools: &[CpuPool], keys: &[K]) -> usize {
        let mut splits = 0;
        for fallback in [None, Some(FALLBACK)] {
            // One part makes the whole block one task. With 100 parts, large nodes have large children.
            for parts in [1, 8, 100] {
                let settings = settings(parts, 8, fallback);
                let expected = sequential(keys, &settings);
                splits += expected.0.splits;
                for pool in pools {
                    assert_eq!(sort(pool, keys, &settings), expected, "{parts} parts");
                }
            }
        }
        splits
    }
    let pools = [1, 2, 3, 8].map(pool);
    let bits = random_values(1, 8_000);
    let map = |key: fn(u64) -> u64| -> Vec<u64> { bits.iter().copied().map(key).collect() };
    let cast = |bits: &[u64]| -> Vec<u32> { bits.iter().map(|&bits| bits as u32).collect() };
    let mut splits = vec![
        check(&pools, &bits),
        check(&pools, &cast(&bits)),
        check(
            &pools,
            &bits.iter().map(|&bits| bits as i32).collect::<Vec<_>>(),
        ),
        check(
            &pools,
            &bits.iter().map(|&bits| bits as i64).collect::<Vec<_>>(),
        ),
        // Any bits are a valid float: these include NaNs, both signs and every exponent.
        check(
            &pools,
            &bits
                .iter()
                .map(|&bits| f32::from_bits(bits as u32))
                .collect::<Vec<_>>(),
        ),
        check(
            &pools,
            &bits.iter().copied().map(f64::from_bits).collect::<Vec<_>>(),
        ),
        // Every order of magnitude.
        check(&pools, &map(|bits| bits >> (bits % 64))),
        // A dense cluster with a few keys far from it.
        check(
            &pools,
            &map(|bits| {
                if bits % 1_000 == 0 {
                    bits
                } else {
                    bits % 5_000
                }
            }),
        ),
        // One key has half of the copies, so a large child is constant.
        check(
            &pools,
            &map(|bits| if bits % 2 == 0 { 1 << 40 } else { bits >> 8 }),
        ),
    ];
    let mut ordered = bits.clone();
    ordered.sort_unstable();
    splits.push(check(&pools, &ordered));
    ordered.reverse();
    splits.push(check(&pools, &ordered));
    assert!(splits.iter().all(|&splits| splits > 6), "{splits:?}");
}

#[test]
fn large_leaves_are_finished_in_both_arrays() {
    let bits = random_values(2, 20_000);
    // Half of the keys are equal. The second input has no other key near them, so their bin is constant.
    let mixed = |bits: &u64| if bits & 1 == 0 { 1 << 40 } else { bits >> 8 };
    let isolated = |bits: &u64| if bits & 1 == 0 { 1 << 40 } else { bits >> 34 };
    let inputs: [Vec<u64>; 2] = [
        bits.iter().map(mixed).collect(),
        bits.iter().map(isolated).collect(),
    ];
    let pool = pool(3);
    let mut seen = HashSet::new();
    for keys in &inputs {
        for max_depth in [1, 2, 3] {
            let settings = settings(100, max_depth, None);
            let limit = settings.target(keys.len()).limit() as usize;
            let result = sort(&pool, keys, &settings);
            assert_eq!(result, sequential(keys, &settings));
            let large = result.1.iter().filter(|leaf| leaf.range.len() > limit);
            seen.extend(large.map(|leaf| (leaf.depth % 2, leaf.reason)));
        }
    }
    for expected in [
        (0, LeafReason::DepthLimit),
        (1, LeafReason::DepthLimit),
        (1, LeafReason::Constant),
    ] {
        assert!(seen.contains(&expected), "{seen:?}");
    }
}

#[test]
fn blocks_that_cannot_be_split_are_one_leaf() {
    let pool = pool(2);
    let many = random_values(3, 2_000);
    let shallow = settings(8, 0, None);
    let deep = settings(8, 8, None);
    let cases: [(&[u64], &BlockSettings, LeafReason); 5] = [
        (&[], &deep, LeafReason::AtMostOneKey),
        (&[3], &deep, LeafReason::AtMostOneKey),
        (&[3; 2_000], &deep, LeafReason::Constant),
        (&many[..32], &deep, LeafReason::Small),
        (&many, &shallow, LeafReason::DepthLimit),
    ];
    for (keys, settings, reason) in cases {
        let (stats, leaves) = sort(&pool, keys, settings);
        assert_eq!(stats, BlockStats::default());
        let range = 0..keys.len();
        let depth = 0;
        assert_eq!(
            leaves,
            [BlockLeaf {
                range,
                depth,
                reason
            }]
        );
    }
}

#[test]
fn the_plan_counts_every_worker_and_decides_at_its_limit() {
    let keys = random_values(4, 19_800);
    let mut settings = settings(100, 8, None);
    let sequential_plan = settings.memory_plan::<u64>(19_800).unwrap();
    // C = 198 keys and L = 217, so at most 90 nodes of one depth are large: 91 nodes of 218 keys do not
    // fit. B = 4 gives 49 cells.
    let path = settings.memory_plan::<u64>(217).unwrap().metadata_bytes();
    let plan = |workers| block_plan::<u64>(count(workers), &settings, 19_800).unwrap();
    let extra = plan(1).total_bytes() - sequential_plan.total_bytes();
    let positions = 8 * 90 * 49 * size_of::<usize>();
    // The 40 chunks of the root each have one slice per cell. The plan already has one set of cursors.
    let slices = 39 * 49 * 2 * size_of::<usize>();
    let records = extra - path - positions - slices;
    // A record holds at least the two slices of its nodes, and one more position.
    assert_eq!(records % (3 * 90 * 9), 0);
    assert!(records / (3 * 90 * 9) >= 5 * size_of::<usize>());
    assert_eq!(plan(5).total_bytes(), plan(1).total_bytes() + 4 * path);
    assert_eq!(plan(5).scratch_bytes(), sequential_plan.scratch_bytes());
    // A block that is not large is one task, so the workers do not change its plan.
    let small = BlockSettings {
        tolerance_percent: 10_000,
        ..settings
    };
    assert_eq!(block_plan(count(5), &small, 19_800), Some(sequential_plan));
    let exact = BlockSettings {
        tolerance_percent: 0,
        ..self::settings(1, 8, None)
    };
    assert_eq!(exact.target(19_800).limit(), 19_800);
    assert_eq!(
        block_plan(count(5), &exact, 19_800),
        exact.memory_plan::<u64>(19_800)
    );
    assert!(block_plan::<u64>(count(2), &settings, usize::MAX).is_none());
    let huge = NonZeroUsize::MAX;
    assert!(block_plan::<u64>(huge, &settings, 19_800).is_none());

    let total = plan(3).total_bytes();
    let pool = pool(3);
    settings.budget = MemoryBudget::Bytes(total);
    assert!(sort(&pool, &keys, &settings).0.splits > 1);
    settings.budget = MemoryBudget::Bytes(total - 1);
    let (stats, leaves) = sort(&pool, &keys, &settings);
    assert_eq!(stats, BlockStats::default());
    assert_eq!(leaves.len(), 1);
    assert_eq!(leaves[0].reason, LeafReason::MemoryBudget);
}

#[test]
fn leaves_run_at_the_same_time_on_the_given_pool() {
    let pool = pool(4);
    let mut keys = random_values(5, 20_000);
    let started = AtomicUsize::new(0);
    let workers = Mutex::new(HashSet::new());
    // The first leaves wait for each other. A sequential execution fails after the deadline.
    let deadline = Instant::now() + Duration::from_secs(20);
    sort_block(&pool, &mut keys, &settings(16, 8, None), |_| {
        let first = workers.lock().unwrap().insert(thread::current().id());
        if first {
            started.fetch_add(1, Ordering::SeqCst);
        }
        while started.load(Ordering::SeqCst) < 4 && Instant::now() < deadline {
            thread::yield_now();
        }
    })
    .unwrap();
    assert_eq!(started.load(Ordering::SeqCst), 4);
    assert!(Instant::now() < deadline);
    let own = pool.run(|| rayon::broadcast(|_| thread::current().id()));
    assert_eq!(workers.into_inner().unwrap(), own.into_iter().collect());
}

#[test]
fn a_panic_in_the_callback_reaches_the_caller_and_keeps_the_pool() {
    let pool = pool(3);
    let keys = random_values(6, 20_000);
    let settings = settings(16, 8, None);
    let leaves = AtomicUsize::new(0);
    let result = catch_unwind(AssertUnwindSafe(|| {
        sort_block(&pool, &mut keys.clone(), &settings, |_| {
            assert!(leaves.fetch_add(1, Ordering::SeqCst) != 10, "leaf 10");
        })
    }));
    assert_eq!(result.unwrap_err().downcast_ref(), Some(&"leaf 10"));
    assert_eq!(sort(&pool, &keys, &settings), sequential(&keys, &settings));
}

#[test]
fn concurrent_blocks_share_one_pool() {
    let pool = pool(3);
    let settings = settings(16, 8, Some(FALLBACK));
    thread::scope(|scope| {
        for seed in 0..6 {
            let (pool, settings) = (&pool, &settings);
            scope.spawn(move || {
                let keys = random_values(seed, 10_000);
                assert_eq!(sort(pool, &keys, settings), sequential(&keys, settings));
            });
        }
    });
}

#[test]
fn a_presorted_block_is_one_leaf_on_every_pool() {
    let pools = [1, 3, 8].map(pool);
    let ascending: Vec<u64> = (0..20_000).map(|value| value * 7).collect();
    let descending: Vec<u64> = ascending.iter().rev().copied().collect();
    let mut almost = ascending.clone();
    almost.swap(19_998, 19_999);
    for (keys, reason) in [
        (&ascending, Some(LeafReason::Sorted)),
        (&descending, Some(LeafReason::Reversed)),
        (&almost, None),
    ] {
        let detect = BlockSettings {
            detect_presorted: true,
            ..settings(8, 8, None)
        };
        let expected = sequential(keys, &detect);
        for pool in &pools {
            let (stats, leaves) = sort(pool, keys, &detect);
            assert_eq!((stats, leaves.clone()), expected);
            match reason {
                Some(reason) => {
                    assert_eq!(leaves.len(), 1);
                    assert_eq!(
                        (leaves[0].range.clone(), leaves[0].reason),
                        (0..keys.len(), reason)
                    );
                }
                None => assert!(leaves.len() > 1),
            }
        }
    }
}

#[test]
fn a_block_up_to_the_standard_size_is_one_leaf_on_every_pool() {
    let pools = [1, 3, 8].map(pool);
    let keys = random_values(17, 3_001);
    for (max_keys, standard) in [(0, false), (3_000, false), (3_001, true), (1_000_000, true)] {
        let below = BlockSettings {
            standard_max_keys: max_keys,
            detect_presorted: true,
            ..settings(8, 8, None)
        };
        let expected = sequential(&keys, &below);
        for pool in &pools {
            let (stats, leaves) = sort(pool, &keys, &below);
            assert_eq!((stats, leaves.clone()), expected);
            let one = leaves.len() == 1 && leaves[0].reason == LeafReason::Standard;
            assert_eq!(one, standard, "{max_keys}");
            if standard {
                assert_eq!(
                    (stats, leaves[0].range.clone()),
                    (BlockStats::default(), 0..3_001)
                );
            }
        }
    }
}

#[test]
fn the_sample_grid_gives_the_leaves_of_the_sequential_sort_on_every_pool() {
    let pools = [1, 3, 8].map(pool);
    let mut cluster: Vec<u64> = (0..19_800_u64)
        .map(|i| 1_000_000 + i * 7_919 % 20_000)
        .collect();
    cluster.extend((0..100).map(|i| i * 3));
    cluster.extend((0..100).map(|i| u64::MAX - i * 5));
    cluster.rotate_left(4_321);
    for keys in [cluster, random_values(23, 20_000)] {
        for fallback in [None, Some(FALLBACK)] {
            let sampled = BlockSettings {
                sampled_splitters: true,
                ..settings(8, 8, fallback)
            };
            let expected = sequential(&keys, &sampled);
            for pool in &pools {
                assert_eq!(sort(pool, &keys, &sampled), expected);
            }
        }
    }
}

#[test]
fn the_order_of_a_block_from_its_chunks_is_the_order_of_the_block() {
    use ralps_core::key_order;
    use ralps_cpu::key_order_chunks;
    let pools = [1, 4].map(pool);
    let ascending: Vec<u64> = (0..1_000).collect();
    let mut cases = vec![
        ascending.clone(),
        ascending.iter().rev().copied().collect(),
        vec![5; 1_000],
    ];
    // One descent at each position near the boundaries of chunks of 100 keys, in both directions.
    for position in [0, 98, 99, 100, 101, 199, 998] {
        let mut keys = ascending.clone();
        keys.swap(position, position + 1);
        cases.push(keys.iter().rev().copied().collect());
        cases.push(keys);
    }
    // A constant chunk inside a descending block, and a block that turns at a boundary.
    let mut plateau: Vec<u64> = ascending.iter().rev().copied().collect();
    plateau[100..200].fill(850);
    plateau[200..]
        .iter_mut()
        .for_each(|key| *key = (*key).min(799));
    cases.push(plateau);
    let mut turn = ascending.clone();
    turn[100..].reverse();
    cases.push(turn);
    for keys in &cases {
        for chunk in [1, 2, 99, 100, 101, 1_000, 5_000] {
            for pool in &pools {
                assert_eq!(
                    pool.run(|| key_order_chunks(keys, chunk)),
                    key_order(keys),
                    "chunk {chunk}"
                );
            }
        }
    }
    assert_eq!(key_order_chunks::<u64>(&[], 10), (true, true));
    assert_eq!(key_order_chunks(&[1_u64, 0], 0), (false, true));
}
