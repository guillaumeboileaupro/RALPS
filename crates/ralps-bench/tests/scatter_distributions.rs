//! Scatters every protocol distribution with uneven chunks, empty bins and hot bins (R06, Lemma 3).
//!
//! This test is here because `ralps-core` must not depend on the generators.

mod common;

use std::cell::Cell;

use common::bits;
use ralps_bench::{Distribution, GeneratedKey, InputSpec, Mode, Order};
use ralps_core::{
    reference_sort, scatter, BlockGrid, Bounds, Histogram, SortKey, SortParameters, WorkerOffsets,
};

const COUNT: usize = 20_000;

/// Shapes seen over all scatters, to check that the cases this test is about really occur.
#[derive(Default)]
struct Seen {
    empty_bins: Cell<usize>,
    /// Scatters where one bin holds at least 90% of the keys. It cannot hold all of them when there is
    /// more than one bin, because the smallest and largest keys are in the first and last bins.
    hot_bins: Cell<usize>,
    /// Scatters where one worker holds every key of a hot bin and other workers hold none of them.
    empty_workers: Cell<usize>,
}

/// Chunk lengths that sum to `count`: equal chunks, one chunk, and uneven chunks with empty ones.
fn chunkings(count: usize) -> Vec<Vec<usize>> {
    let equal = vec![count / 8; 8].into_iter().chain([count % 8]).collect();
    let first = 1.min(count);
    let second = (count - first) / 2;
    let lopsided = vec![0, first, 0, second, 0, count - first - second, 0];
    let mut cycling = Vec::new();
    let mut left = count;
    for &length in [0, 1, 7, 0, 300, 2, 4_096, 0, 13].iter().cycle() {
        if left == 0 {
            break;
        }
        cycling.push(length.min(left));
        left -= length.min(left);
    }
    vec![equal, vec![count], lopsided, cycling]
}

fn split<'a, K>(keys: &'a [K], lengths: &[usize]) -> Vec<&'a [K]> {
    let mut rest = keys;
    let chunks = lengths.iter().map(|&length| {
        let (chunk, tail) = rest.split_at(length);
        rest = tail;
        chunk
    });
    let chunks = chunks.collect();
    assert!(rest.is_empty());
    chunks
}

/// Count each chunk, reserve the ranges and scatter, then compare with a stable sort by cell.
/// Check `keys` with the chunkings of [`chunkings`] and the `extra` chunkings.
fn check_block<K: SortKey>(
    keys: &[K],
    grid_intervals: usize,
    seen: &Seen,
    name: &str,
    extra: &[Vec<usize>],
) {
    let parameters = SortParameters {
        grid_intervals,
        ..SortParameters::default()
    };
    let grid = BlockGrid::union(&Bounds::of(keys), &parameters.validate().unwrap());
    let cell_of = |key: K| grid.cell_of(key);
    let mut expected = keys.to_vec();
    expected.sort_by_cached_key(|&key| cell_of(key).unwrap());
    let mut sorted = keys.to_vec();
    reference_sort(&mut sorted);
    for lengths in chunkings(keys.len())
        .into_iter()
        .chain(extra.iter().cloned())
    {
        let chunks = split(keys, &lengths);
        let rows: Vec<Histogram> = chunks
            .iter()
            .map(|chunk| Histogram::count(&grid, chunk).unwrap())
            .collect();
        let offsets = WorkerOffsets::new(grid.cell_count(), &rows, &lengths).unwrap();
        let mut output = sorted.clone();
        output.reverse();
        scatter(&chunks, &offsets, cell_of, &mut output).unwrap();
        assert_eq!(bits(&output), bits(&expected), "{name} {lengths:?}");

        let bins = offsets.bins();
        let sizes: Vec<usize> = (0..grid.cell_count())
            .map(|cell| bins.range(cell).unwrap().len())
            .collect();
        seen.empty_bins
            .set(seen.empty_bins.get() + sizes.iter().filter(|&&size| size == 0).count());
        let hot = (0..grid.cell_count()).max_by_key(|&cell| sizes[cell]);
        if let Some(hot) = hot {
            let is_hot = sizes.len() > 1 && sizes[hot] * 10 >= keys.len() * 9;
            if is_hot {
                seen.hot_bins.set(seen.hot_bins.get() + 1);
            }
            let owners = (0..chunks.len())
                .filter(|&worker| !offsets.range(worker, hot).unwrap().is_empty())
                .count();
            if is_hot && owners == 1 && chunks.len() > 1 {
                seen.empty_workers.set(seen.empty_workers.get() + 1);
            }
        }
        // Lemma 4: once each cell is sorted, the block is sorted, without a merge.
        for cell in 0..grid.cell_count() {
            reference_sort(&mut output[bins.range(cell).unwrap()]);
        }
        // The reference sort is a permutation, and keys equal in the total order have equal bits.
        assert_eq!(bits(&output), bits(&sorted), "{name} {lengths:?}");
    }
}

fn check<K: GeneratedKey>(distribution: Distribution<K>, order: Order, seen: &Seen) {
    let spec = InputSpec {
        distribution,
        order,
        count: COUNT,
        seed: 5,
    };
    let name = format!("{:?} {order:?}", spec.distribution);
    let input = spec.build().unwrap();
    for grid_intervals in [2, 16, 256] {
        check_block(input.keys(), grid_intervals, seen, &name, &[]);
    }
}

/// Scatter every distribution of one key type, and check that empty bins, hot bins and workers
/// without keys in a hot bin all occur.
fn check_type<K: GeneratedKey>(low: K, high: K, large: K) {
    let seen = Seen::default();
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
    let wide = Distribution::Uniform { low, high };
    for order in [Order::Generated, Order::Ascending, Order::Descending] {
        check(wide.clone(), order, &seen);
    }
    for distribution in [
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
    ] {
        check(distribution, Order::Generated, &seen);
    }
    // The distributions spread the keys of a hot bin over every chunk. Here the hot bin holds the 19,000
    // copies of `large` and one chunk holds them all. The first chunk only has copies of `high`, which
    // are in the last bin.
    let constant = |key, count| {
        let spec = InputSpec {
            distribution: Distribution::Constant { key },
            order: Order::Generated,
            count,
            seed: 5,
        };
        spec.build().unwrap().keys().to_vec()
    };
    let keys = [constant(high, 1_000), constant(large, 19_000)].concat();
    for grid_intervals in [2, 16, 256] {
        let chunks = [vec![1_000, 19_000], vec![0, 1_000, 0, 19_000, 0]];
        check_block(&keys, grid_intervals, &seen, "hot chunk", &chunks);
    }
    assert!(seen.empty_bins.get() > 0);
    assert!(seen.hot_bins.get() > 0);
    assert!(seen.empty_workers.get() > 0);
}

#[test]
fn u32_distributions_are_scattered_into_their_cells() {
    check_type(0, u32::MAX, 1_000_000);
}

#[test]
fn u64_distributions_are_scattered_into_their_cells() {
    check_type(0, u64::MAX, 1_000_000);
}

#[test]
fn i32_distributions_are_scattered_into_their_cells() {
    check_type(i32::MIN, i32::MAX, 1_000_000);
}

#[test]
fn i64_distributions_are_scattered_into_their_cells() {
    check_type(i64::MIN, i64::MAX, 1_000_000);
}

#[test]
fn f32_distributions_are_scattered_into_their_cells() {
    check_type(f32::MIN, f32::MAX, 1e6);
}

#[test]
fn f64_distributions_are_scattered_into_their_cells() {
    check_type(f64::MIN, f64::MAX, 1e6);
}

#[test]
fn special_float_keys_are_scattered_with_their_bits() {
    let values = vec![
        f64::NAN,
        -f64::NAN,
        f64::from_bits(0x7ff0_0000_0000_0001),
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
        f64::from_bits(1),
        f64::MAX,
        f64::MIN,
        -1.0,
        1.0,
    ];
    check(
        Distribution::Duplicates { values },
        Order::Generated,
        &Seen::default(),
    );
}

#[test]
fn tiny_blocks_have_more_workers_than_keys() {
    let seen = Seen::default();
    for count in [0, 1, 2, 3, 9] {
        let keys: Vec<u64> = (0..count as u64).map(|key| key * key).collect();
        check_block(&keys, 2, &seen, "tiny", &[]);
        check_block(&keys, 256, &seen, "tiny", &[]);
    }
}
