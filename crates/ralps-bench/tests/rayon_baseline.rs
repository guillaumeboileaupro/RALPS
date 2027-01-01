//! Checks the parallel standard sort of P13.6: `par_sort_unstable_by` of Rayon on a pool of the measured size gives
//! the bits of `reference_sort`, and `--rayon` adds it after the earlier sorters without moving them.

use std::num::NonZeroUsize;

use ralps_bench::{measure, Sorter};
use ralps_core::{reference_sort, SortKey};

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

/// Floats whose order is only total with `total_cmp`: NaN payloads of both signs, both zeros, infinities and
/// subnormals, repeated across the block.
fn hard_floats(len: usize) -> Vec<f64> {
    let special = [
        f64::from_bits(0x7FF8_0000_0000_0001),
        f64::from_bits(0xFFF8_0000_0000_0002),
        f64::from_bits(0x7FF0_0000_0000_0003),
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE / 4.0,
        -f64::MIN_POSITIVE / 8.0,
    ];
    spread(len as u64)
        .into_iter()
        .enumerate()
        .map(|(i, bits)| match i % 5 {
            0 => special[i / 5 % special.len()],
            _ => (bits >> 11) as f64 - (1_u64 << 52) as f64,
        })
        .collect()
}

#[test]
fn rayon_is_named_by_its_workers() {
    assert_eq!(Sorter::Rayon(count(4)).to_string(), "rayon-4");
    assert_eq!(Sorter::Parallel(count(4)).to_string(), "parallel-4");
}

#[test]
fn rayon_keeps_the_bits_of_the_reference_sort() {
    let workers = [count(1), count(2), count(4)];
    let sorters: Vec<Sorter> = std::iter::once(Sorter::Reference)
        .chain(workers.iter().copied().map(Sorter::Rayon))
        .collect();
    let block_settings = settings(count(4)).unwrap();
    let floats = hard_floats(60_000);
    let constant = vec![7_u64; 50_000];
    let descending: Vec<u64> = (0..50_000_u64).rev().collect();
    // `measure` refuses any output whose bits differ from those of `reference_sort`.
    let results = measure(&floats, &block_settings, &sorters, 1, 2, 9).unwrap();
    for keys in [spread(70_000), constant, descending, Vec::new(), vec![3]] {
        let others = measure(&keys, &block_settings, &sorters, 1, 2, 9).unwrap();
        assert_eq!(others.len(), sorters.len());
    }
    for result in &results[1..] {
        assert!(matches!(result.sorter, Sorter::Rayon(_)));
        assert_eq!(result.elapsed_ns.len(), 2);
        assert_eq!((result.splits, result.leaves), (0, 1));
        assert_eq!(result.largest_sorted_leaf, floats.len());
    }
    // The oracle itself orders the special floats by their bits.
    let mut expected = floats.clone();
    reference_sort(&mut expected);
    let negative_zero = expected
        .iter()
        .position(|key| key.key_bits() == (-0.0_f64).to_bits());
    let positive_zero = expected
        .iter()
        .position(|key| key.key_bits() == 0.0_f64.to_bits());
    assert!(negative_zero < positive_zero);
}

#[test]
fn rayon_follows_the_earlier_sorters_with_the_same_workers() {
    let earlier = matrix_sorters(count(12), false, false);
    let names: Vec<String> = earlier.iter().map(ToString::to_string).collect();
    assert_eq!(
        names,
        [
            "std",
            "sequential",
            "parallel-1",
            "parallel-2",
            "parallel-4",
            "parallel-8",
            "parallel-12"
        ]
    );
    let with_rayon = matrix_sorters(count(12), true, false);
    assert_eq!(with_rayon[..earlier.len()], earlier[..]);
    let rayon: Vec<Sorter> = with_rayon[earlier.len()..].to_vec();
    let parallel: Vec<Sorter> = earlier
        .iter()
        .filter_map(|sorter| match sorter {
            Sorter::Parallel(workers) => Some(Sorter::Rayon(*workers)),
            _ => None,
        })
        .collect();
    assert_eq!(rayon, parallel);
    // On a machine of 3 processors, the last pool has 3 workers for both sorters.
    let small = matrix_sorters(count(3), true, false);
    assert_eq!(small.last(), Some(&Sorter::Rayon(count(3))));
    assert!(small.contains(&Sorter::Parallel(count(3))));
}
