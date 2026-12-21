//! Checks the parallel scatter and its disjoint writes (METHOD.md, Sections 6 and 12, R06, R10, Lemma 3).

use std::collections::HashSet;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use ralps_core::ContractViolation::{
    CountMismatch, KeyOutsideBounds, OutputTooSmall, RangeExhausted,
};
use ralps_core::{ContractViolation, WorkerOffsets};
use ralps_cpu::{scatter_chunks, CpuPool};

/// A key with its position in the input, so that a lost or repeated key is visible.
type Tagged = (u64, usize);

const UNWRITTEN: Tagged = (u64::MAX, usize::MAX);

fn pool(workers: usize) -> CpuPool {
    CpuPool::new(NonZeroUsize::new(workers).unwrap()).unwrap()
}

fn random_values(seed: u64, count: usize) -> Vec<u64> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state ^ (state >> 29)) >> 8
        })
        .collect()
}

fn reserve(chunks: &[&[Tagged]], bins: usize) -> WorkerOffsets {
    let count = |chunk: &&[Tagged]| {
        let mut row = vec![0_u64; bins];
        chunk.iter().for_each(|key| row[key.0 as usize] += 1);
        row
    };
    let rows: Vec<Vec<u64>> = chunks.iter().map(count).collect();
    let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
    WorkerOffsets::new(bins, &rows, &lengths).unwrap()
}

fn bin_of(key: Tagged) -> Result<usize, ContractViolation> {
    Ok(key.0 as usize)
}

#[test]
fn every_position_is_written_once_in_stable_order() {
    let pools = [1, 2, 3, 8].map(pool);
    for seed in 0..60 {
        let shape = random_values(seed, 3);
        let bins = 1 + shape[0] as usize % 40;
        let chunk_count = shape[1] as usize % 30;
        // Bin 0 is hot in some cases. Some chunks are empty.
        let hot = shape[2] % 3 == 1;
        let mut chunks: Vec<Vec<Tagged>> = Vec::new();
        let mut tag = 0;
        for size in random_values(seed + 100, chunk_count) {
            let bin = |value: u64| {
                if hot && value % 8 < 7 {
                    0
                } else {
                    value / 8 % bins as u64
                }
            };
            let values = random_values(size, size as usize % 200);
            let chunk = values.into_iter().map(|value| {
                tag += 1;
                (bin(value), tag - 1)
            });
            chunks.push(chunk.collect());
        }
        let chunks: Vec<&[Tagged]> = chunks.iter().map(|chunk| &chunk[..]).collect();
        let offsets = reserve(&chunks, bins);
        // The tags follow the input, so this is the stable order by bin, computed without offsets.
        let mut expected = chunks.concat();
        expected.sort_unstable();
        // Two more positions must stay unchanged.
        expected.extend([UNWRITTEN; 2]);
        for pool in &pools {
            let mut output = vec![UNWRITTEN; tag + 2];
            scatter_chunks(pool, &chunks, &offsets, bin_of, &mut output).unwrap();
            assert_eq!(output, expected, "seed {seed}");
        }
    }
}

#[test]
fn blocks_without_bins_or_keys_are_accepted() {
    let pool = pool(2);
    for (chunks, bins) in [(0, 0), (0, 3), (2, 0), (2, 3)] {
        let chunks: Vec<&[Tagged]> = vec![&[]; chunks];
        let offsets = reserve(&chunks, bins);
        let mut output = [UNWRITTEN];
        scatter_chunks(&pool, &chunks, &offsets, bin_of, &mut output).unwrap();
        assert_eq!(output, [UNWRITTEN]);
    }
}

#[test]
fn invalid_calls_are_rejected_before_any_write() {
    let pool = pool(2);
    let keys: Vec<Tagged> = [0, 1, 1, 0, 0].into_iter().zip(0..).collect();
    let chunks = [&keys[..3], &keys[3..]];
    let offsets = reserve(&chunks, 2);
    let reject = |chunks: &[&[Tagged]], length: usize| {
        let mut output = vec![UNWRITTEN; length];
        let result = scatter_chunks(&pool, chunks, &offsets, bin_of, &mut output);
        assert_eq!(output, vec![UNWRITTEN; length]);
        result.unwrap_err()
    };
    assert_eq!(reject(&chunks, 4), OutputTooSmall);
    assert_eq!(reject(&chunks[..1], 5), CountMismatch);
    assert_eq!(reject(&[chunks[0], chunks[1], &[]], 5), CountMismatch);
    assert_eq!(reject(&[&keys[..2], &keys[2..]], 5), CountMismatch);
}

#[test]
fn the_error_of_the_first_chunk_is_returned_and_ranges_are_never_exceeded() {
    // Chunk c has the keys 2c and 2c + 1, one in each bin.
    let keys: Vec<Tagged> = (0..40).map(|tag| (tag as u64 % 2, tag)).collect();
    let chunks: Vec<&[Tagged]> = keys.chunks(2).collect();
    let offsets = reserve(&chunks, 2);
    for pool in [1, 2, 8].map(pool) {
        let run = |bin_of: &(dyn Fn(Tagged) -> Result<usize, ContractViolation> + Sync)| {
            let mut output = vec![UNWRITTEN; 40];
            let result = scatter_chunks(&pool, &chunks, &offsets, bin_of, &mut output);
            (result, output)
        };
        // From chunk 5, both keys go to bin 0. The second one must not enter the range of chunk 6.
        let (result, output) = run(&|(bin, tag)| Ok(if tag < 10 { bin as usize } else { 0 }));
        assert_eq!(result, Err(RangeExhausted { worker: 5, bin: 0 }));
        for chunk in 0..20 {
            assert_eq!(output[chunk], (0, 2 * chunk));
            let expected = if chunk < 5 {
                (1, 2 * chunk + 1)
            } else {
                UNWRITTEN
            };
            assert_eq!(output[20 + chunk], expected);
        }
        let (result, _) = run(&|(bin, tag)| Ok(if tag < 7 { bin as usize } else { usize::MAX }));
        let bin = usize::MAX;
        assert_eq!(result, Err(RangeExhausted { worker: 3, bin }));
        // Different errors in several chunks.
        let (result, _) = run(&|(bin, tag)| match tag {
            6 => Err(KeyOutsideBounds),
            30 => Err(CountMismatch),
            _ => Ok(bin as usize),
        });
        assert_eq!(result, Err(KeyOutsideBounds));
    }
}

#[test]
fn chunks_are_scattered_at_the_same_time_by_the_given_pool() {
    let pool = pool(4);
    let keys: Vec<Tagged> = (0..4).map(|tag| (0, tag)).collect();
    let chunks: Vec<&[Tagged]> = keys.chunks(1).collect();
    let started = AtomicUsize::new(0);
    let workers = Mutex::new(HashSet::new());
    // Each chunk waits for the three others. A sequential execution fails after the deadline.
    let deadline = Instant::now() + Duration::from_secs(20);
    let wait = |key: Tagged| {
        workers.lock().unwrap().insert(thread::current().id());
        started.fetch_add(1, Ordering::SeqCst);
        while started.load(Ordering::SeqCst) < 4 && Instant::now() < deadline {
            thread::yield_now();
        }
        bin_of(key)
    };
    let mut output = vec![UNWRITTEN; 4];
    scatter_chunks(&pool, &chunks, &reserve(&chunks, 1), wait, &mut output).unwrap();
    assert_eq!(output, keys);
    let own = pool.run(|| rayon::broadcast(|_| thread::current().id()));
    assert_eq!(workers.into_inner().unwrap(), own.into_iter().collect());
}
