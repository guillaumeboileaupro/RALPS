//! Checks the timed samplesort of P14.3: `Sorter::Samplesort` runs `ralps_cpu::samplesort` on a pool of the measured
//! size, gives the bits of `reference_sort`, records its splits and leaves, and `--samplesort` adds it after the
//! earlier sorters without moving them.

use std::num::NonZeroUsize;

use ralps_bench::{measure, Sorter};
use ralps_cpu::SAMPLE_MIN_KEYS;

#[path = "../src/bin/common/mod.rs"]
mod bench_common;

use bench_common::{matrix_sorters, settings};

fn count(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).unwrap()
}

fn spread(len: u64) -> Vec<u64> {
    (0..len)
        .map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .collect()
}

/// Floats with NaN payloads of both signs, both zeros and infinities, repeated across the block.
fn hard_floats(len: usize) -> Vec<f64> {
    let special = [
        f64::from_bits(0x7FF8_0000_0000_0001),
        f64::from_bits(0xFFF8_0000_0000_0002),
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    spread(len as u64)
        .into_iter()
        .enumerate()
        .map(|(i, bits)| match i % 7 {
            0 => special[i / 7 % special.len()],
            _ => (bits >> 11) as f64 - (1_u64 << 52) as f64,
        })
        .collect()
}

#[test]
fn samplesort_is_named_by_its_workers() {
    assert_eq!(Sorter::Samplesort(count(4)).to_string(), "samplesort-4");
    assert_eq!(Sorter::Samplesort(count(12)).to_string(), "samplesort-12");
}

#[test]
fn samplesort_keeps_the_bits_of_the_reference_sort_and_records_its_splits() {
    let workers = [count(1), count(2), count(4)];
    let sorters: Vec<Sorter> = std::iter::once(Sorter::Reference)
        .chain(workers.iter().copied().map(Sorter::Samplesort))
        .collect();
    let block_settings = settings(count(4)).unwrap();
    let large = 4 * SAMPLE_MIN_KEYS + 321;
    // `measure` refuses any output whose bits differ from those of `reference_sort`.
    let spread_results =
        measure(&spread(large as u64), &block_settings, &sorters, 1, 2, 9).unwrap();
    let float_results = measure(&hard_floats(large), &block_settings, &sorters, 1, 2, 9).unwrap();
    for results in [&spread_results, &float_results] {
        assert_eq!(results.len(), sorters.len());
        for result in &results[1..] {
            assert!(matches!(result.sorter, Sorter::Samplesort(_)));
            assert_eq!(result.elapsed_ns.len(), 2);
            // A block above the size of a split is split once into buckets, each of them a leaf.
            assert!(result.splits >= 1, "{result:?}");
            assert!(result.leaves > 1, "{result:?}");
            assert_eq!(result.largest_sorted_leaf, 0);
        }
    }
    // A small block is one leaf without a split; a constant one too.
    let small = measure(&spread(1_000), &block_settings, &sorters, 1, 2, 9).unwrap();
    let constant = measure(&vec![7_u64; large], &block_settings, &sorters, 1, 2, 9).unwrap();
    for results in [&small, &constant] {
        for result in &results[1..] {
            assert_eq!((result.splits, result.leaves), (0, 1), "{result:?}");
        }
    }
    let descending: Vec<u64> = (0..large as u64).rev().collect();
    for keys in [descending, Vec::new(), vec![3]] {
        let others = measure(&keys, &block_settings, &sorters, 1, 2, 9).unwrap();
        assert_eq!(others.len(), sorters.len());
    }
}

#[test]
fn samplesort_follows_the_earlier_sorters_with_the_same_workers() {
    let with_rayon = matrix_sorters(count(12), true, false);
    let all = matrix_sorters(count(12), true, true);
    assert_eq!(all[..with_rayon.len()], with_rayon[..]);
    let samplesort: Vec<Sorter> = all[with_rayon.len()..].to_vec();
    let expected: Vec<Sorter> = with_rayon
        .iter()
        .filter_map(|sorter| match sorter {
            Sorter::Parallel(workers) => Some(Sorter::Samplesort(*workers)),
            _ => None,
        })
        .collect();
    assert_eq!(samplesort, expected);
    // Without Rayon, the samplesort follows the parallel recursion.
    let without_rayon = matrix_sorters(count(12), false, true);
    let earlier = matrix_sorters(count(12), false, false);
    assert_eq!(without_rayon[..earlier.len()], earlier[..]);
    assert_eq!(without_rayon[earlier.len()..], expected[..]);
    let small = matrix_sorters(count(3), true, true);
    assert_eq!(small.last(), Some(&Sorter::Samplesort(count(3))));
}
