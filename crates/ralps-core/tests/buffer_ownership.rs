//! Checks the primary and scratch buffers and their reconciliation (METHOD.md, Section 8, R14).

use std::ops::Range;

use ralps_core::Buffer::{Primary, Scratch};
use ralps_core::ContractViolation::{CountMismatch, InvalidLeaves, OutputTooSmall};
use ralps_core::{
    allocate_scratch, check_sorted, reference_sort, scatter, BlockGrid, Bounds, Buffer, Buffers,
    Histogram, Leaf, SortKey, SortParameters, WorkerOffsets,
};

fn leaf(range: Range<usize>, buffer: Buffer) -> Leaf {
    Leaf { range, buffer }
}

#[test]
fn each_scatter_moves_the_keys_to_the_other_buffer() {
    assert_eq!(Primary.other(), Scratch);
    assert_eq!(Scratch.other(), Primary);
    let buffers: Vec<Buffer> = (0..5).map(Buffer::at_depth).collect();
    assert_eq!(buffers, [Primary, Scratch, Primary, Scratch, Primary]);
    assert_eq!(Buffer::at_depth(64), Primary);
    assert_eq!(Buffer::at_depth(usize::MAX), Scratch);
}

#[test]
fn scratch_allocation_fails_without_aborting() {
    assert_eq!(allocate_scratch(3, 7_u32), Some(vec![7, 7, 7]));
    assert_eq!(allocate_scratch(0, 7_u32), Some(vec![]));
    // These sizes do not fit the address space, so the allocation is refused.
    assert_eq!(allocate_scratch(usize::MAX, 0_u64), None);
    assert_eq!(allocate_scratch(usize::MAX / 8 + 1, 0_u64), None);
}

#[test]
fn scratch_must_have_the_length_of_the_block() {
    let mut primary = [3_u32, 1, 2];
    assert_eq!(
        Buffers::new(&mut primary, &mut [0; 2]).unwrap_err(),
        OutputTooSmall
    );
    assert_eq!(
        Buffers::new(&mut primary, &mut [0; 4]).unwrap_err(),
        CountMismatch
    );
    let mut scratch = [0; 3];
    let buffers = Buffers::new(&mut primary, &mut scratch).unwrap();
    assert_eq!((buffers.len(), buffers.is_empty()), (3, false));
    assert!(Buffers::<u8>::new(&mut [], &mut []).unwrap().is_empty());
}

#[test]
fn ranges_are_read_in_one_buffer_and_written_in_the_other() {
    let mut primary = [1_u32, 2, 3, 4];
    let mut scratch = [5, 6, 7, 8];
    let mut buffers = Buffers::new(&mut primary, &mut scratch).unwrap();
    let (source, target) = buffers.scatter_pair(Primary, 1..3).unwrap();
    assert_eq!(source, [2, 3]);
    target.copy_from_slice(&[20, 30]);
    let (source, target) = buffers.scatter_pair(Scratch, 2..4).unwrap();
    assert_eq!(source, [30, 8]);
    target[1] = 40;
    assert_eq!(buffers.keys_mut(Primary, 0..4).unwrap(), [1, 2, 3, 40]);
    assert_eq!(buffers.keys_mut(Scratch, 0..4).unwrap(), [5, 20, 30, 8]);
    assert!(buffers.scatter_pair(Primary, 3..5).is_none());
    assert!(buffers.keys_mut(Scratch, 2..5).is_none());
    assert_eq!(buffers.keys_mut(Scratch, 4..4).unwrap(), []);
}

#[test]
fn both_arrays_are_cut_at_the_same_position() {
    for keys in 0..=3 {
        let (mut primary, mut scratch) = ([1_u32, 2, 3], [4, 5, 6]);
        let buffers = Buffers::new(&mut primary, &mut scratch).unwrap();
        let (first, second) = buffers.split_at(keys).unwrap();
        for (mut part, range) in [(first, 0..keys), (second, keys..3)] {
            assert_eq!(part.len(), range.len());
            let all = 0..part.len();
            let (source, target) = part.scatter_pair(Buffer::Primary, all).unwrap();
            assert_eq!(source, &[1, 2, 3][range.clone()]);
            assert_eq!(target, &[4, 5, 6][range]);
        }
    }
    let (mut primary, mut scratch) = ([1_u32, 2, 3], [4, 5, 6]);
    let buffers = Buffers::new(&mut primary, &mut scratch).unwrap();
    assert!(buffers.split_at(4).is_none());
}

#[test]
fn reconcile_copies_only_the_scratch_leaves() {
    let mut primary = [1_u32, 2, 3, 4, 5, 6];
    let mut scratch = [10, 20, 30, 40, 50, 60];
    let buffers = Buffers::new(&mut primary, &mut scratch).unwrap();
    let leaves = [
        leaf(0..1, Primary),
        leaf(1..3, Scratch),
        leaf(3..3, Scratch),
        leaf(3..4, Primary),
        leaf(4..6, Scratch),
    ];
    assert_eq!(buffers.reconcile(&leaves), Ok(4));
    assert_eq!(primary, [1, 20, 30, 4, 50, 60]);
    assert_eq!(scratch, [10, 20, 30, 40, 50, 60]);
    let buffers = Buffers::<u32>::new(&mut [], &mut []).unwrap();
    assert_eq!(buffers.reconcile(&[]), Ok(0));
}

#[test]
fn leaves_that_do_not_cover_the_block_once_are_rejected_before_any_copy() {
    #[allow(clippy::reversed_empty_ranges)]
    let cases = [
        vec![],
        vec![leaf(0..2, Scratch)],
        vec![leaf(0..2, Scratch), leaf(3..4, Scratch)],
        vec![leaf(0..3, Scratch), leaf(2..4, Scratch)],
        vec![leaf(2..4, Scratch), leaf(0..2, Scratch)],
        vec![leaf(0..4, Scratch), leaf(4..5, Scratch)],
        vec![leaf(1..4, Scratch)],
        vec![
            leaf(0..3, Scratch),
            leaf(3..1, Scratch),
            leaf(1..4, Scratch),
        ],
        vec![
            leaf(0..2, Scratch),
            leaf(2..4, Scratch),
            leaf(0..4, Primary),
        ],
    ];
    for leaves in cases {
        let mut primary = [1_u32, 2, 3, 4];
        let mut scratch = [9; 4];
        let buffers = Buffers::new(&mut primary, &mut scratch).unwrap();
        assert_eq!(buffers.reconcile(&leaves), Err(InvalidLeaves), "{leaves:?}");
        assert_eq!(primary, [1, 2, 3, 4], "{leaves:?}");
    }
    let message = InvalidLeaves.to_string();
    assert_eq!(message, "the leaves do not cover the block exactly once");
}

/// Settings of the test recursion: leaf size, grid intervals and depth limit.
#[derive(Clone, Copy)]
struct Recursion {
    small: usize,
    grid_intervals: usize,
    max_depth: usize,
}

/// Sort the keys of `range`, held in the buffer of `depth`, and record the leaves in position order.
///
/// This is a test driver for the buffers, not the recursion of P06: it splits every node larger than
/// `small` with the union grid and one chunk per 5 keys.
fn process<K: SortKey>(
    buffers: &mut Buffers<'_, K>,
    range: Range<usize>,
    depth: usize,
    settings: Recursion,
    leaves: &mut Vec<Leaf>,
) {
    let buffer = Buffer::at_depth(depth);
    let keys = buffers.keys_mut(buffer, range.clone()).unwrap();
    let bounds = Bounds::of(keys);
    let parameters = SortParameters {
        grid_intervals: settings.grid_intervals,
        ..SortParameters::default()
    };
    let grid = BlockGrid::union(&bounds, &parameters.validate().unwrap());
    if keys.len() <= settings.small || depth == settings.max_depth || grid.cell_count() < 2 {
        reference_sort(keys);
        leaves.push(Leaf { range, buffer });
        return;
    }
    let (source, target) = buffers.scatter_pair(buffer, range.clone()).unwrap();
    let chunks: Vec<&[K]> = source.chunks(5).collect();
    let rows: Vec<Histogram> = chunks
        .iter()
        .map(|chunk| Histogram::count(&grid, chunk).unwrap())
        .collect();
    let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
    let offsets = WorkerOffsets::new(grid.cell_count(), &rows, &lengths).unwrap();
    scatter(&chunks, &offsets, |key| grid.cell_of(key), target).unwrap();
    for cell in 0..grid.cell_count() {
        let child = offsets.bins().range(cell).unwrap();
        if !child.is_empty() {
            let child = range.start + child.start..range.start + child.end;
            process(buffers, child, depth + 1, settings, leaves);
        }
    }
}

/// Sort `keys` with the test recursion, reconcile, and check the result and the copied keys.
fn check_recursion<K: SortKey>(keys: &[K], settings: Recursion) -> Vec<Leaf> {
    let Some(&fill) = keys.first() else {
        return Vec::new();
    };
    let mut primary = keys.to_vec();
    let mut scratch = allocate_scratch(keys.len(), fill).unwrap();
    let mut buffers = Buffers::new(&mut primary, &mut scratch).unwrap();
    let mut leaves = Vec::new();
    process(&mut buffers, 0..keys.len(), 0, settings, &mut leaves);
    let in_scratch: usize = leaves
        .iter()
        .filter(|leaf| leaf.buffer == Scratch)
        .map(|leaf| leaf.range.len())
        .sum();
    assert_eq!(buffers.reconcile(&leaves), Ok(in_scratch));
    assert_eq!(check_sorted(keys, &primary), Ok(()));
    leaves
}

/// SplitMix64, so that the test needs no dependency, which `ralps-core` must not have.
fn random_values(seed: u64, count: usize) -> Vec<u64> {
    let mut state = seed;
    let mut next = move || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut value = state;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^ (value >> 31)
    };
    (0..count).map(|_| next()).collect()
}

#[test]
fn leaves_in_both_buffers_reconcile_into_the_sorted_block() {
    let mut buffers_seen = [false; 2];
    let mut record = |leaves: &[Leaf]| {
        for leaf in leaves {
            buffers_seen[usize::from(leaf.buffer == Scratch)] = true;
        }
    };
    for (seed, count) in [(1, 0), (2, 1), (3, 7), (4, 100), (5, 1_000)] {
        let values = random_values(seed, count);
        for max_depth in [0, 1, 2, 3, 8] {
            for grid_intervals in [2, 3, 8] {
                let settings = Recursion {
                    small: 4,
                    grid_intervals,
                    max_depth,
                };
                record(&check_recursion(&values, settings));
                let small: Vec<u32> = values.iter().map(|&value| (value % 50) as u32).collect();
                record(&check_recursion(&small, settings));
                let signed: Vec<i64> = values.iter().map(|&value| value as i64 >> 20).collect();
                record(&check_recursion(&signed, settings));
                let floats: Vec<f64> = values.iter().map(|&value| f64::from_bits(value)).collect();
                record(&check_recursion(&floats, settings));
                let narrow: Vec<f32> = values
                    .iter()
                    .map(|&value| (value % 9) as f32 - 4.0)
                    .collect();
                record(&check_recursion(&narrow, settings));
            }
        }
    }
    assert_eq!(buffers_seen, [true, true]);
}

#[test]
fn leaf_buffers_follow_the_depth() {
    let keys: Vec<u32> = (0..64).rev().collect();
    let settings = |max_depth| Recursion {
        small: 4,
        grid_intervals: 2,
        max_depth,
    };
    // The root is a leaf in the primary buffer, and its children are in the scratch buffer.
    assert_eq!(check_recursion(&keys, settings(0)), [leaf(0..64, Primary)]);
    let children = check_recursion(&keys, settings(1));
    assert!(children.len() > 1);
    assert!(children.iter().all(|leaf| leaf.buffer == Scratch));
    // Distinct keys always split, so a leaf with more than `small` keys is at depth 2.
    let grandchildren = check_recursion(&keys, settings(2));
    let large = grandchildren.iter().filter(|leaf| leaf.range.len() > 4);
    assert!(large.clone().count() > 0);
    assert!(large.clone().all(|leaf| leaf.buffer == Primary));
}
