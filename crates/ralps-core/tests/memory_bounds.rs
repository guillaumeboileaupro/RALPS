//! Checks the depth bound, the single scratch array and the metadata bound of a block (METHOD.md,
//! Section 8, R08, R14, Lemma 5).

use std::mem::{size_of, size_of_val};
use std::num::NonZeroUsize;
use std::ops::Range;

use ralps_core::{
    check_node, check_sorted, choose_split, max_union_cells, node_metadata_bytes, reference_sort,
    reserve_scratch, scatter, BlockGrid, Bounds, Buffer, Buffers, CostModel, Histogram, Leaf,
    LeafReason, MemoryBudget, MemoryPlan, Partition, Region, RegionGrid, SortConfig, SortKey,
    SortParameters, TargetLoad, WorkerOffsets, INDEX_ENTRIES_PER_CELL,
};

fn config(max_depth: usize) -> SortConfig {
    let parameters = SortParameters {
        grid_intervals: 4,
        small_node_keys: 16,
        chunk_keys: 64,
        max_depth,
    };
    parameters.validate().unwrap()
}

fn plan<K: SortKey>(keys: usize, config: &SortConfig) -> MemoryPlan<K> {
    MemoryPlan::new(keys, config, max_union_cells(config).unwrap()).unwrap()
}

#[test]
fn metadata_and_plan_sizes_are_checked() {
    // 3 boundaries of 4 bytes and 3 x 8 index entries of 4 bytes. Words of 8 bytes: 5 x 3 cell
    // counters, 4 x 2 bin counters, 3 first cells, 2 bin counts, 3 bins of cells and 3 positions. Ranges
    // of 16 bytes: 4 x 2 for the chunks and 2 cursors.
    assert_eq!(
        node_metadata_bytes::<u32>(3, 2, 4),
        Some(3 * (4 + 32) + 34 * 8 + 10 * 16)
    );
    assert_eq!(node_metadata_bytes::<f32>(0, 0, 0), Some(16));
    let max = usize::MAX;
    assert!(node_metadata_bytes::<u64>(max / 60, 0, 0).is_some());
    for (cells, bins, chunks) in [
        (0, 0, max),                   // chunks + 1
        (0, 0, max - 1),               // chunks + 3
        (max / 8, 0, 9),               // cell counters
        (1, max / 2, 3),               // bin counters
        (max / 2 + 1, max / 6 + 1, 0), // sum of the words
        (max / 8 + 1, 0, 0),           // bytes of the words
        (0, max / 1_000, 99),          // bytes of the ranges
        (0, max / 2_000, 99),          // words and ranges
        (max / 12, 0, 0),              // boundaries and words
    ] {
        let bytes = node_metadata_bytes::<u64>(cells, bins, chunks);
        assert_eq!(bytes, None, "{cells} {bins} {chunks}");
    }
    // Products that would wrap to a small value: cell counters, bytes of the words and of the ranges.
    for (cells, bins, chunks) in [
        (max / 8 + 1, 0, 7),
        (max / 8 - 1, 0, 0),
        (0, (max / 16 + 1) / 1_024, 1_023),
    ] {
        let bytes = node_metadata_bytes::<u32>(cells, bins, chunks);
        assert_eq!(bytes, None, "{cells} {bins} {chunks}");
    }

    let config = config(8);
    // 2B - 1 = 7 cells in each of the seven regions.
    assert_eq!(max_union_cells(&config), Some(49));
    let block = plan::<u64>(1_000, &config);
    assert_eq!(block.keys(), 1_000);
    assert_eq!(block.depth_bound(), 8);
    assert_eq!(block.scratch_bytes(), 8_000);
    // 16 chunks, 49 cells and 49 bins: 49 boundaries and indexes of 40 bytes, 18 x 49 + 19 x 49 + 2
    // words and 17 x 49 ranges per node, for 9 depths.
    assert_eq!(block.metadata_bytes(), 9 * (1_960 + 8 * 1_815 + 16 * 833));
    assert_eq!(block.total_bytes(), 8_000 + 9 * 29_808);
    // Lemma 5 (a): the depth is also at most n - 1.
    assert_eq!(plan::<u64>(3, &config).depth_bound(), 2);
    assert_eq!(plan::<u64>(1, &config).depth_bound(), 0);
    let empty = plan::<u64>(0, &config);
    assert_eq!((empty.depth_bound(), empty.scratch_bytes()), (0, 0));
    assert_eq!(empty.metadata_bytes(), 1_960 + 8 * 247 + 16 * 49);
    // The scratch, the metadata of one node, the metadata of the path, and their sum can overflow.
    assert_eq!(MemoryPlan::<u64>::new(max / 8 + 1, &config, 49), None);
    assert_eq!(MemoryPlan::<u64>::new(10, &config, max / 16), None);
    let node = node_metadata_bytes::<u64>(max / 160, max / 160, 1).unwrap();
    assert!(node.checked_mul(10).is_none());
    assert_eq!(MemoryPlan::<u64>::new(10, &config, max / 160), None);
    assert!(MemoryPlan::<u64>::new(1, &config, max / 160).is_some());
    let (keys, root_only) = (max / 16, crate::config(0));
    assert!(keys.checked_mul(8).is_some());
    assert!(node_metadata_bytes::<u64>(20, 20, keys.div_ceil(64)).is_some());
    assert_eq!(MemoryPlan::<u64>::new(keys, &root_only, 20), None);

    let wide = SortParameters {
        grid_intervals: usize::MAX / 2,
        small_node_keys: usize::MAX / 2,
        chunk_keys: usize::MAX / 2,
        max_depth: 8,
    };
    assert_eq!(max_union_cells(&wide.validate().unwrap()), None);
}

#[test]
fn more_metadata_is_added_to_the_total() {
    let base = plan::<u32>(1_000, &config(3));
    let larger = base.with_more_metadata(10).unwrap();
    assert_eq!(larger.metadata_bytes(), base.metadata_bytes() + 10);
    assert_eq!(larger.total_bytes(), base.total_bytes() + 10);
    assert_eq!(larger.scratch_bytes(), base.scratch_bytes());
    assert_eq!(larger.keys(), base.keys());
    assert_eq!(larger.depth_bound(), base.depth_bound());
    assert_eq!(base.with_more_metadata(0), Some(base));
    // The total overflows before the metadata, because it also has the scratch.
    let room = usize::MAX - base.total_bytes();
    assert!(base.with_more_metadata(room).is_some());
    assert!(base.with_more_metadata(room + 1).is_none());
}

#[test]
fn the_budget_admits_scratch_up_to_its_limit() {
    let plan = plan::<u32>(100, &config(8));
    let total = plan.total_bytes();
    assert!(MemoryBudget::Unlimited.admits(usize::MAX));
    assert!(MemoryBudget::Bytes(total).admits(total));
    assert!(!MemoryBudget::Bytes(total - 1).admits(total));
    assert_eq!(
        reserve_scratch(&plan, MemoryBudget::Bytes(total), 7_u32),
        Ok(vec![7; 100])
    );
    assert_eq!(
        reserve_scratch(&plan, MemoryBudget::Unlimited, 0_u32)
            .unwrap()
            .len(),
        100
    );
    let refused = reserve_scratch(&plan, MemoryBudget::Bytes(total - 1), 0_u32);
    assert_eq!(refused, Err(LeafReason::MemoryBudget));
    assert_eq!(
        reserve_scratch(&plan, MemoryBudget::Bytes(0), 0_u32),
        Err(LeafReason::MemoryBudget)
    );
    // A refused budget is a leaf that must still be sorted.
    assert!(LeafReason::MemoryBudget.needs_sort());
}

/// What the test recursion observed.
#[derive(Default)]
struct Trace {
    depth: usize,
    live_metadata: usize,
    peak_metadata: usize,
    splits: usize,
    leaves: Vec<Leaf>,
    reasons: Vec<LeafReason>,
}

fn eight_workers() -> CostModel {
    CostModel {
        workers: NonZeroUsize::new(8).unwrap(),
        ..CostModel::default()
    }
}

/// Test recursion with the guards, the buffers of P05 and one chunk per `chunk_keys` keys. It adds
/// the measured metadata of each split node while its children are processed. It is not the recursion of the
/// crate.
fn process<K: SortKey>(
    buffers: &mut Buffers<'_, K>,
    range: Range<usize>,
    depth: usize,
    config: &SortConfig,
    trace: &mut Trace,
) {
    trace.depth = trace.depth.max(depth);
    let buffer = Buffer::at_depth(depth);
    let keys = buffers.keys_mut(buffer, range.clone()).unwrap();
    let bounds = Bounds::of(keys);
    let grid = BlockGrid::union(&bounds, config);
    let choice = check_node(&bounds, keys.len(), depth, config).map_or_else(
        || {
            let counts = Histogram::count(&grid, keys).unwrap();
            let workers = NonZeroUsize::new(8).unwrap();
            let target = TargetLoad::new(keys.len() as u64, workers, workers, 10);
            let partitions = [
                Partition::cells(counts.counts()),
                Partition::coalesce(counts.counts(), &target).unwrap(),
            ];
            choose_split(&eight_workers(), &partitions).map(|(index, _)| partitions[index].clone())
        },
        Err,
    );
    let partition = match choice {
        Ok(partition) => partition,
        Err(reason) => {
            if reason.needs_sort() {
                reference_sort(keys);
            }
            trace.leaves.push(Leaf { range, buffer });
            trace.reasons.push(reason);
            return;
        }
    };
    let (source, target) = buffers.scatter_pair(buffer, range.clone()).unwrap();
    let chunks: Vec<&[K]> = source.chunks(config.chunk_keys()).collect();
    let cell_rows: Vec<Histogram> = chunks
        .iter()
        .map(|chunk| Histogram::count(&grid, chunk).unwrap())
        .collect();
    let cell_counts = cell_rows
        .iter()
        .cloned()
        .reduce(|sum, row| sum.merge(&row).unwrap())
        .unwrap();
    let rows: Vec<Vec<u64>> = cell_rows
        .iter()
        .map(|row| partition.group(row.counts()).unwrap())
        .collect();
    let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
    let offsets = WorkerOffsets::new(partition.bin_count(), &rows, &lengths).unwrap();
    let bin_of = |key: K| partition.bin_of_cell(grid.cell_of(key)?);
    scatter(&chunks, &offsets, bin_of, target).unwrap();

    let cells = grid.cell_count();
    assert!(cells <= max_union_cells(config).unwrap());
    // Measure the structures of the node instead of trusting the formula.
    let bins = partition.bin_count();
    let interior: usize = Region::ALL
        .iter()
        .filter_map(|&region| grid.region(region))
        .map(|grid| size_of_val(grid.interior()))
        .sum();
    let index: usize = Region::ALL
        .iter()
        .filter_map(|&region| grid.region(region))
        .map(RegionGrid::index_bytes)
        .sum();
    let counters = cell_rows.iter().chain([&cell_counts]);
    let counters: usize = counters.map(|row| size_of_val(row.counts())).sum();
    let rows: usize = rows.iter().map(|row| size_of_val(&row[..])).sum();
    let first_cells = (bins + 1) * size_of::<usize>();
    // The partition also holds the bin of each cell.
    let chosen = first_cells + size_of_val(partition.counts()) + cells * size_of::<usize>();
    let ranges: usize = (0..chunks.len())
        .flat_map(|chunk| (0..bins).map(move |bin| (chunk, bin)))
        .map(|(chunk, bin)| size_of_val(&offsets.range(chunk, bin).unwrap()))
        .sum();
    let cursors = bins * size_of::<Range<usize>>();
    let positions = size_of_val(offsets.bins().positions());
    let metadata = interior + index + counters + rows + chosen + ranges + cursors + positions;
    let modeled = node_metadata_bytes::<K>(cells, bins, chunks.len()).unwrap();
    // The model counts one boundary per cell, and a region has one interior boundary less. It also
    // counts the largest index of every cell.
    assert!(metadata <= modeled);
    assert!(index <= cells * INDEX_ENTRIES_PER_CELL * size_of::<u32>());
    if size_of::<usize>() == 8 {
        let largest_index = cells * INDEX_ENTRIES_PER_CELL * size_of::<u32>();
        let unused = cells * size_of::<K>() - interior + largest_index - index;
        assert_eq!(modeled - metadata, unused);
    }
    trace.splits += 1;
    trace.live_metadata += metadata;
    trace.peak_metadata = trace.peak_metadata.max(trace.live_metadata);
    let children: Vec<Range<usize>> = (0..partition.bin_count())
        .map(|bin| offsets.bins().range(bin).unwrap())
        .filter(|child| !child.is_empty())
        .collect();
    for child in children {
        let child = range.start + child.start..range.start + child.end;
        process(buffers, child, depth + 1, config, trace);
    }
    trace.live_metadata -= metadata;
}

/// Sort `keys` within `budget` and check the result and the plan.
fn check_recursion<K: SortKey>(keys: &[K], max_depth: usize, budget: MemoryBudget) -> Trace {
    let config = config(max_depth);
    let plan = plan::<K>(keys.len(), &config);
    let mut primary = keys.to_vec();
    let mut trace = Trace::default();
    let root = check_node(&Bounds::of(keys), keys.len(), 0, &config);
    let scratch = match root {
        Some(reason) => Err(reason),
        None => keys.first().map_or(Err(LeafReason::AtMostOneKey), |&fill| {
            reserve_scratch(&plan, budget, fill)
        }),
    };
    match scratch {
        Err(reason) => {
            // The block is one leaf, sorted without any scratch.
            if reason.needs_sort() {
                reference_sort(&mut primary);
            }
            trace.reasons.push(reason);
        }
        Ok(mut scratch) => {
            assert_eq!(scratch.len(), keys.len());
            let mut buffers = Buffers::new(&mut primary, &mut scratch).unwrap();
            process(&mut buffers, 0..keys.len(), 0, &config, &mut trace);
            let copied = buffers.reconcile(&trace.leaves).unwrap();
            assert!(copied <= keys.len());
        }
    }
    assert_eq!(check_sorted(keys, &primary), Ok(()));
    assert!(trace.depth <= plan.depth_bound(), "depth {}", trace.depth);
    assert!(trace.peak_metadata <= plan.metadata_bytes());
    assert_eq!(trace.live_metadata, 0);
    trace
}

fn random_values(seed: u64, count: usize) -> Vec<u64> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            state >> 11
        })
        .collect()
}

#[test]
fn the_recursion_stays_within_the_plan() {
    let trace = check_recursion(&random_values(1, 20_000), 8, MemoryBudget::Unlimited);
    assert!(trace.splits > 1 && trace.depth >= 1);
    assert!(trace
        .leaves
        .iter()
        .any(|leaf| leaf.buffer == Buffer::Scratch));
    // A geometric sequence keeps splitting until the depth limit.
    let geometric: Vec<u64> = (0..64).flat_map(|shift| [1_u64 << shift; 100]).collect();
    let trace = check_recursion(&geometric, 3, MemoryBudget::Unlimited);
    assert_eq!(trace.depth, 3);
    check_recursion(&geometric, 0, MemoryBudget::Unlimited);
    // Every key distinct, all regions of floats, and integers that end in no-progress leaves.
    check_recursion(
        &(0..20_000_i32).rev().collect::<Vec<_>>(),
        8,
        MemoryBudget::Unlimited,
    );
    let nan = |payload: u64| f64::from_bits(0x7ff8_0000_0000_0000 | payload);
    let floats: Vec<f64> = (0..10_000_u64)
        .map(|i| match i % 7 {
            0 => -nan(i),
            1 => f64::NEG_INFINITY,
            2 => -(i as f64) * 1.5,
            3 => {
                if i % 2 == 0 {
                    -0.0
                } else {
                    0.0
                }
            }
            4 => (i as f64).powi(3),
            5 => f64::INFINITY,
            _ => nan(i),
        })
        .collect();
    let trace = check_recursion(&floats, 8, MemoryBudget::Unlimited);
    assert!(trace.splits >= 1);
    let two: Vec<u32> = (0..5_000).map(|i| 7 + i % 2).collect();
    let trace = check_recursion(&two, 8, MemoryBudget::Unlimited);
    assert_eq!(trace.reasons, [LeafReason::NoProgress]);
    // Lemma 5 (a): three keys reach depth at most 2 whatever the depth limit.
    check_recursion(&[3_u32, 1, 2], 8, MemoryBudget::Unlimited);
}

#[test]
fn a_refused_budget_sorts_the_block_as_one_leaf() {
    let keys = random_values(2, 5_000);
    let total = plan::<u64>(keys.len(), &config(8)).total_bytes();
    let trace = check_recursion(&keys, 8, MemoryBudget::Bytes(total - 1));
    assert_eq!(trace.reasons, [LeafReason::MemoryBudget]);
    assert_eq!(trace.splits, 0);
    let trace = check_recursion(&keys, 8, MemoryBudget::Bytes(total));
    assert!(trace.splits >= 1);
    // A constant or tiny block needs no scratch, so the budget does not matter.
    let trace = check_recursion(&[9_i32; 1_000], 8, MemoryBudget::Bytes(0));
    assert_eq!(trace.reasons, [LeafReason::Constant]);
    let trace = check_recursion::<i32>(&[], 8, MemoryBudget::Bytes(0));
    assert_eq!(trace.reasons, [LeafReason::AtMostOneKey]);
    let trace = check_recursion(&[5_u32, 1, 4], 8, MemoryBudget::Bytes(0));
    assert_eq!(trace.reasons, [LeafReason::Small]);
}
