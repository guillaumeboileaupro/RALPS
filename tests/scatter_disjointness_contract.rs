//! Executable checks for R06 and Lemma 3 of METHOD.md.
//! The functions below are test references, not the production scatter.

use std::ops::Range;

/// One row per worker and one column per bin.
type Ranges = Vec<Vec<Range<usize>>>;

#[derive(Debug, PartialEq)]
enum ContractError {
    Overflow,
    WorkerCountMismatch,
    ChunkCountMismatch,
    OutputTooSmall,
    RangeExhausted { worker: usize, bin: usize },
}

fn checked_sum(values: impl IntoIterator<Item = usize>) -> Result<usize, ContractError> {
    values
        .into_iter()
        .try_fold(0_usize, |sum, value| sum.checked_add(value))
        .ok_or(ContractError::Overflow)
}

/// Apply start(t,j) = O_j + sum_{s<t} h_sj literally after validating the counts.
fn reserve(
    counts: &[Vec<usize>],
    chunk_lengths: &[usize],
    capacity: usize,
) -> Result<Ranges, ContractError> {
    if counts.len() != chunk_lengths.len() {
        return Err(ContractError::WorkerCountMismatch);
    }
    for (row, &length) in counts.iter().zip(chunk_lengths) {
        if checked_sum(row.iter().copied())? != length {
            return Err(ContractError::ChunkCountMismatch);
        }
    }
    if checked_sum(chunk_lengths.iter().copied())? > capacity {
        return Err(ContractError::OutputTooSmall);
    }
    let start = |worker: usize, bin: usize| {
        let bin_offset: usize = counts.iter().flat_map(|row| &row[..bin]).sum();
        let earlier_workers: usize = counts[..worker].iter().map(|row| row[bin]).sum();
        bin_offset + earlier_workers
    };
    let ranges = counts.iter().enumerate().map(|(worker, row)| {
        let reserve_bin = |(bin, &count)| start(worker, bin)..start(worker, bin) + count;
        row.iter().enumerate().map(reserve_bin).collect()
    });
    Ok(ranges.collect())
}

fn count(chunks: &[&[u64]], bins: usize, bin_of: fn(u64) -> usize) -> Vec<Vec<usize>> {
    let count_chunk = |chunk: &&[u64]| {
        let mut row = vec![0; bins];
        chunk.iter().for_each(|&key| row[bin_of(key)] += 1);
        row
    };
    chunks.iter().map(count_chunk).collect()
}

/// Interleave the workers one key at a time. Each output slot accepts a single write.
fn scatter(
    chunks: &[&[u64]],
    ranges: &Ranges,
    bin_of: fn(u64) -> usize,
    output: &mut [Option<u64>],
) -> Result<(), ContractError> {
    let mut cursors = ranges.clone();
    let longest = chunks.iter().map(|chunk| chunk.len()).max().unwrap_or(0);
    for step in 0..longest {
        for worker in (0..chunks.len()).rev() {
            let Some(&key) = chunks[worker].get(step) else {
                continue;
            };
            let bin = bin_of(key);
            let position = cursors[worker][bin]
                .next()
                .ok_or(ContractError::RangeExhausted { worker, bin })?;
            assert_eq!(output[position].replace(key), None, "double write");
        }
    }
    Ok(())
}

fn assert_exact_cover(ranges: &Ranges, total: usize) {
    let mut owners = vec![None; total];
    for (worker, row) in ranges.iter().enumerate() {
        for (bin, range) in row.iter().enumerate() {
            for position in range.clone() {
                assert_eq!(owners[position].replace((bin, worker)), None, "overlap");
            }
        }
    }
    assert!(owners.iter().all(Option::is_some), "uncovered position");
    assert!(
        owners.is_sorted(),
        "ranges must follow bin, then worker order"
    );
}

fn tens(key: u64) -> usize {
    (key / 10) as usize
}

#[test]
fn worked_example_matches_documented_offsets() {
    let counts = [vec![2, 1, 3], vec![1, 4, 1]];
    let ranges = reserve(&counts, &[6, 6], 12).unwrap();
    assert_eq!(ranges, [[0..2, 3..4, 8..11], [2..3, 4..8, 11..12]]);
    assert_exact_cover(&ranges, 12);
}

#[test]
fn every_small_count_matrix_reserves_an_exact_cover() {
    const WORKERS: usize = 3;
    const BINS: usize = 3;
    const VALUES: usize = 3;
    for code in 0..VALUES.pow((WORKERS * BINS) as u32) {
        let digit = |cell: usize| code / VALUES.pow(cell as u32) % VALUES;
        let counts: Vec<Vec<usize>> = (0..WORKERS)
            .map(|worker| (0..BINS).map(|bin| digit(worker * BINS + bin)).collect())
            .collect();
        let lengths: Vec<usize> = counts.iter().map(|row| row.iter().sum()).collect();
        let total = lengths.iter().sum();
        assert_exact_cover(&reserve(&counts, &lengths, total).unwrap(), total);
    }
}

#[test]
fn scatter_handles_uneven_chunks_with_empty_and_hot_bins() {
    // Bin 1 is empty, bin 2 is hot, and one worker has no keys.
    let chunks: [&[u64]; 4] = [&[25, 3, 21, 25, 29, 30], &[], &[20], &[31, 25, 0]];
    let ranges = reserve(&count(&chunks, 4, tens), &[6, 0, 1, 3], 10).unwrap();
    assert_exact_cover(&ranges, 10);

    let mut output = vec![None; 10];
    scatter(&chunks, &ranges, tens, &mut output).unwrap();
    let mut written: Vec<u64> = output.into_iter().flatten().collect();
    assert_eq!(written.len(), 10);
    assert!(written.is_sorted_by_key(|&key| tens(key)));

    let mut expected = chunks.concat();
    expected.sort_unstable();
    written.sort_unstable();
    assert_eq!(written, expected);
}

#[test]
fn empty_input_reserves_nothing() {
    assert_exact_cover(&reserve(&[vec![0, 0]], &[0], 0).unwrap(), 0);
    assert_eq!(reserve(&[], &[], 0), Ok(vec![]));
}

#[test]
fn changed_bins_are_caught_by_the_cursor_check() {
    // Both rows have the right sum, so the checks before the scatter cannot detect the change.
    let counted: [&[u64]; 2] = [&[1, 11], &[2, 12]];
    let scattered: [&[u64]; 2] = [&[1, 3], &[2, 12]];
    let ranges = reserve(&count(&counted, 2, tens), &[2, 2], 4).unwrap();
    let mut output = vec![None; 4];
    assert_eq!(
        scatter(&scattered, &ranges, tens, &mut output),
        Err(ContractError::RangeExhausted { worker: 0, bin: 0 })
    );
}

#[test]
fn invalid_reservations_are_rejected_before_writes() {
    let counts = [vec![2, 1], vec![0, 3]];
    let reject = |lengths: &[usize], capacity| reserve(&counts, lengths, capacity).unwrap_err();
    assert_eq!(reject(&[3, 3], 5), ContractError::OutputTooSmall);
    assert_eq!(reject(&[2, 4], 6), ContractError::ChunkCountMismatch);
    assert_eq!(reject(&[6], 6), ContractError::WorkerCountMismatch);

    let row_overflow = reserve(&[vec![usize::MAX, 1]], &[0], usize::MAX);
    assert_eq!(row_overflow, Err(ContractError::Overflow));
    let total_overflow = reserve(&[vec![usize::MAX], vec![1]], &[usize::MAX, 1], usize::MAX);
    assert_eq!(total_overflow, Err(ContractError::Overflow));
}
