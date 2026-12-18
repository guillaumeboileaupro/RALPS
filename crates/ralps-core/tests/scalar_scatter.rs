//! Checks the scalar scatter against the contract of Section 6 of METHOD.md (R06, Lemmas 3 and 4).

use ralps_core::ContractViolation::{
    CountMismatch, InvalidBoundaries, KeyOutsideBounds, OutputTooSmall, RangeExhausted,
};
use ralps_core::{
    check_sorted, reference_sort, scatter, BlockGrid, Bounds, ContractViolation, Histogram,
    SortKey, SortParameters, WorkerOffsets,
};

fn tens(key: u64) -> Result<usize, ContractViolation> {
    Ok((key / 10) as usize)
}

/// Count each chunk with `bin_of` and reserve the ranges, as the count pass does.
fn reserve<K: Copy>(
    chunks: &[&[K]],
    bins: usize,
    bin_of: impl Fn(K) -> Result<usize, ContractViolation>,
) -> WorkerOffsets {
    let rows: Vec<Vec<u64>> = chunks
        .iter()
        .map(|chunk| {
            let mut row = vec![0; bins];
            chunk.iter().for_each(|&key| row[bin_of(key).unwrap()] += 1);
            row
        })
        .collect();
    let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
    WorkerOffsets::new(bins, &rows, &lengths).unwrap()
}

/// The expected output: the keys of all chunks, in chunk order, stably sorted by bin.
fn stable_by_bin<K: SortKey>(chunks: &[&[K]], bin_of: impl Fn(K) -> usize) -> Vec<K::Bits> {
    let mut keys = chunks.concat();
    keys.sort_by_key(|&key| bin_of(key));
    keys.into_iter().map(SortKey::key_bits).collect()
}

fn bits<K: SortKey>(keys: &[K]) -> Vec<K::Bits> {
    keys.iter().map(|&key| key.key_bits()).collect()
}

#[test]
fn keys_follow_bin_then_chunk_order() {
    // Example D of docs/research/11-worked-examples.md: counts [2,1,3] and [1,4,1].
    let chunks: [&[u64]; 2] = [&[21, 3, 25, 7, 12, 29], &[14, 11, 2, 19, 13, 20]];
    let offsets = reserve(&chunks, 3, tens);
    assert_eq!(offsets.bins().positions(), [0, 3, 8, 12]);
    let mut output = [0; 12];
    scatter(&chunks, &offsets, tens, &mut output).unwrap();
    assert_eq!(output, [3, 7, 2, 12, 14, 11, 19, 13, 21, 25, 29, 20]);
}

#[test]
fn uneven_chunks_with_empty_and_hot_bins_are_placed() {
    // Bin 1 is empty, bin 2 is hot, and one worker has no keys.
    let chunks: [&[u64]; 4] = [&[25, 3, 21, 25, 29, 30], &[], &[20], &[31, 25, 0]];
    let offsets = reserve(&chunks, 4, tens);
    let mut output = [u64::MAX; 12];
    scatter(&chunks, &offsets, tens, &mut output).unwrap();
    assert_eq!(output[..10], [3, 0, 25, 21, 25, 29, 20, 25, 30, 31]);
    // Positions after the keys are not written.
    assert_eq!(output[10..], [u64::MAX; 2]);
    let mut empty: [u64; 0] = [];
    scatter(
        &[&[], &[]],
        &reserve::<u64>(&[&[], &[]], 2, tens),
        tens,
        &mut empty,
    )
    .unwrap();
}

#[test]
fn a_bin_changed_after_counting_is_caught_by_the_cursor() {
    // Both chunks keep their lengths, so the checks before the writes cannot detect the change.
    let counted: [&[u64]; 2] = [&[1, 11], &[2, 12]];
    let scattered: [&[u64]; 2] = [&[1, 3], &[2, 12]];
    let offsets = reserve(&counted, 2, tens);
    let mut output = [0; 4];
    let result = scatter(&scattered, &offsets, tens, &mut output);
    assert_eq!(result, Err(RangeExhausted { worker: 0, bin: 0 }));
    // A bin function that returns a bin that does not exist is caught the same way.
    let beyond = |key: u64| Ok(if key == 12 { 7 } else { (key / 10) as usize });
    let result = scatter(&counted, &offsets, beyond, &mut output);
    assert_eq!(result, Err(RangeExhausted { worker: 1, bin: 7 }));
    let result = scatter(&counted, &offsets, |_| Err(KeyOutsideBounds), &mut output);
    assert_eq!(result, Err(KeyOutsideBounds));
    let result = scatter(&counted, &offsets, |_| Ok(usize::MAX), &mut output);
    assert_eq!(
        result,
        Err(RangeExhausted {
            worker: 0,
            bin: usize::MAX
        })
    );
}

#[test]
fn invalid_calls_are_rejected_before_any_write() {
    let chunks: [&[u64]; 2] = [&[1, 11, 12], &[2, 3]];
    let offsets = reserve(&chunks, 2, tens);
    let reject = |chunks: &[&[u64]], output: &mut [u64]| {
        let before = output.to_vec();
        let error = scatter(chunks, &offsets, tens, output).unwrap_err();
        assert_eq!(output, before);
        error
    };
    assert_eq!(reject(&chunks, &mut [9; 4]), OutputTooSmall);
    assert_eq!(reject(&chunks, &mut []), OutputTooSmall);
    assert_eq!(reject(&chunks[..1], &mut [9; 5]), CountMismatch);
    assert_eq!(
        reject(&[chunks[0], chunks[1], &[]], &mut [9; 5]),
        CountMismatch
    );
    assert_eq!(reject(&[&[1, 11, 12], &[2]], &mut [9; 5]), CountMismatch);
    assert_eq!(reject(&[&[1, 11], &[2, 3, 4]], &mut [9; 5]), CountMismatch);
    // The chunk with too many keys comes after a valid chunk, and the output is long enough for it.
    assert_eq!(
        reject(&[&[1, 11, 12], &[2, 3, 4]], &mut [9; 6]),
        CountMismatch
    );
    // A failing bin function is not called before the checks.
    let mut output = [9; 4];
    let result = scatter(&chunks, &offsets, |_| Err(InvalidBoundaries), &mut output);
    assert_eq!(result, Err(OutputTooSmall));
}

#[test]
fn grid_cells_hold_their_keys_and_sorting_them_sorts_the_block() {
    fn check<K: SortKey>(keys: &[K]) {
        let bounds = Bounds::of(keys);
        for grid_intervals in [2, 3, 8, 100] {
            let parameters = SortParameters {
                grid_intervals,
                ..SortParameters::default()
            };
            let grid = BlockGrid::union(&bounds, &parameters.validate().unwrap());
            let bin_of = |key: K| grid.cell_of(key);
            for chunk_keys in [1, 3, 64, keys.len().max(1)] {
                let chunks: Vec<&[K]> = keys.chunks(chunk_keys).collect();
                let offsets = reserve(&chunks, grid.cell_count(), bin_of);
                let mut output = keys.to_vec();
                output.reverse();
                scatter(&chunks, &offsets, bin_of, &mut output).unwrap();
                let expected = stable_by_bin(&chunks, |key| grid.cell_of(key).unwrap());
                assert_eq!(bits(&output), expected);
                // Lemma 4: once each cell is sorted, the whole block is sorted.
                for cell in 0..grid.cell_count() {
                    reference_sort(&mut output[offsets.bins().range(cell).unwrap()]);
                }
                assert_eq!(check_sorted(keys, &output), Ok(()));
            }
        }
    }
    let mixed: Vec<i64> = (0..997_i64).map(|i| (i * 7_919) % 2_003 - 1_000).collect();
    check(&mixed);
    check::<u32>(&[]);
    check(&[5_u64; 10]);
    check(&(0..300_u32).rev().collect::<Vec<_>>());
    check(&[i32::MAX, -7, 0, 3, -1, 1 << 20, 0, 2, 1, i32::MIN]);
    let nan = |payload: u32| f32::from_bits(0x7fc0_0000 | payload);
    check(&[
        nan(1),
        -nan(3),
        1.5,
        -0.0,
        f32::NEG_INFINITY,
        0.0,
        f32::from_bits(1),
        -2.5,
        -nan(1),
        nan(7),
        f32::INFINITY,
        -0.0,
        1.0,
    ]);
    check(&[
        f64::INFINITY,
        f64::MAX,
        f64::MIN_POSITIVE,
        -1.0,
        f64::MIN,
        0.0,
        -0.0,
        f64::NAN,
    ]);
}

#[test]
fn histograms_of_the_grid_reserve_the_same_ranges() {
    let keys: Vec<u64> = (0..500_u64).map(|i| i * i % 1_009).collect();
    let parameters = SortParameters {
        grid_intervals: 16,
        ..SortParameters::default()
    };
    let grid = BlockGrid::union(&Bounds::of(&keys), &parameters.validate().unwrap());
    let chunks: Vec<&[u64]> = keys.chunks(77).collect();
    let rows: Vec<Histogram> = chunks
        .iter()
        .map(|chunk| Histogram::count(&grid, chunk).unwrap())
        .collect();
    let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
    let offsets = WorkerOffsets::new(grid.cell_count(), &rows, &lengths).unwrap();
    assert_eq!(
        offsets,
        reserve(&chunks, grid.cell_count(), |key| grid.cell_of(key))
    );
    let mut output = vec![0; keys.len()];
    scatter(&chunks, &offsets, |key| grid.cell_of(key), &mut output).unwrap();
    assert_eq!(
        bits(&output),
        stable_by_bin(&chunks, |key| grid.cell_of(key).unwrap())
    );
}
