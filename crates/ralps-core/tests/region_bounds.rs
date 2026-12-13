//! Checks the region bounds (R03) against literal regions and key positions.

use ralps_core::{Bounds, KeyRange, Region, SortKey};

use Region::{
    Negative, NegativeInfinity, NegativeNan, Positive, PositiveInfinity, PositiveNan, Zero,
};

type Extremes<K> = Option<(<K as SortKey>::Bits, <K as SortKey>::Bits)>;

fn extremes<K: SortKey>(range: Option<KeyRange<K>>) -> Extremes<K> {
    range.map(|range| (range.min().key_bits(), range.max().key_bits()))
}

/// Compare with the smallest and largest position in `ascending`, for each region and overall.
fn check<K: SortKey>(ascending: &[(K, Region)], positions: &[usize], bounds: &Bounds<K>) {
    let expected = |selected: &dyn Fn(Region) -> bool| -> Extremes<K> {
        let matching = || positions.iter().filter(|&&p| selected(ascending[p].1));
        let bits = |position: &usize| ascending[*position].0.key_bits();
        Some((bits(matching().min()?), bits(matching().max()?)))
    };
    for region in Region::ALL {
        assert_eq!(extremes(bounds.region(region)), expected(&|r| r == region));
    }
    assert_eq!(extremes(bounds.overall()), expected(&|_| true));
    let first = positions.first();
    assert_eq!(
        bounds.overall().is_none_or(|range| range.is_constant()),
        positions.iter().all(|position| Some(position) == first)
    );
}

/// Check every sequence of up to three keys, and every way to split it into two merged blocks.
fn check_type<K: SortKey>(ascending: &[(K, Region)]) {
    for pair in ascending.windows(2) {
        assert!(
            pair[0].0.total_order(&pair[1].0).is_lt(),
            "invalid test table"
        );
        assert!(pair[0].1 <= pair[1].1, "regions must follow the key order");
    }
    for &(key, region) in ascending {
        assert_eq!(key.region(), region, "{key:?}");
    }
    let count = ascending.len();
    for length in 0..=3_u32 {
        for code in 0..count.pow(length) {
            let positions: Vec<usize> = (0..length)
                .map(|digit| code / count.pow(digit) % count)
                .collect();
            let keys: Vec<K> = positions.iter().map(|&p| ascending[p].0).collect();
            check(ascending, &positions, &Bounds::of(&keys));
            for split in 0..=keys.len() {
                let (left, right) = keys.split_at(split);
                let (left, right) = (Bounds::of(left), Bounds::of(right));
                check(ascending, &positions, &left.merge(right));
                check(ascending, &positions, &right.merge(left));
            }
        }
    }
}

#[test]
fn unsigned_bounds() {
    check_type(&[
        (0, Zero),
        (1, Positive),
        (1 << 31, Positive),
        (u32::MAX, Positive),
    ]);
    check_type(&[
        (0, Zero),
        (1, Positive),
        (1 << 63, Positive),
        (u64::MAX, Positive),
    ]);
}

#[test]
fn signed_bounds() {
    check_type(&[
        (i32::MIN, Negative),
        (-1, Negative),
        (0, Zero),
        (1, Positive),
        (i32::MAX, Positive),
    ]);
    check_type(&[
        (i64::MIN, Negative),
        (-1, Negative),
        (0, Zero),
        (1, Positive),
        (i64::MAX, Positive),
    ]);
}

#[test]
fn float_bounds() {
    let single = |bits: u32, region| (f32::from_bits(bits), region);
    check_type(&[
        single(0xffc0_0000, NegativeNan),
        single(0xff80_0001, NegativeNan),
        single(0xff80_0000, NegativeInfinity),
        single(0xff7f_ffff, Negative),
        single(0x8000_0001, Negative),
        single(0x8000_0000, Zero),
        single(0x0000_0000, Zero),
        single(0x0000_0001, Positive),
        single(0x7f7f_ffff, Positive),
        single(0x7f80_0000, PositiveInfinity),
        single(0x7f80_0001, PositiveNan),
        single(0x7fc0_0000, PositiveNan),
    ]);
    let double = |bits: u64, region| (f64::from_bits(bits), region);
    check_type(&[
        double(0xfff8_0000_0000_0000, NegativeNan),
        double(0xfff0_0000_0000_0001, NegativeNan),
        double(0xfff0_0000_0000_0000, NegativeInfinity),
        double(0xffef_ffff_ffff_ffff, Negative),
        double(0x8000_0000_0000_0001, Negative),
        double(0x8000_0000_0000_0000, Zero),
        double(0x0000_0000_0000_0000, Zero),
        double(0x0000_0000_0000_0001, Positive),
        double(0x7fef_ffff_ffff_ffff, Positive),
        double(0x7ff0_0000_0000_0000, PositiveInfinity),
        double(0x7ff0_0000_0000_0001, PositiveNan),
        double(0x7ff8_0000_0000_0000, PositiveNan),
    ]);
}

#[test]
fn chunks_reduce_to_the_same_bounds_in_any_order() {
    let keys: Vec<i64> = (1..=1_000_i64)
        .map(|index| index.wrapping_mul(-0x61c8_8646_80b5_83eb) >> (index % 64))
        .collect();
    let expected = Bounds::of(&keys);
    assert_eq!(
        keys.iter().min(),
        expected.overall().map(|range| range.min()).as_ref()
    );
    assert_eq!(
        keys.iter().max(),
        expected.overall().map(|range| range.max()).as_ref()
    );
    for chunk in [1, 7, 64, 999, 1_000, 5_000] {
        let parts: Vec<Bounds<i64>> = keys.chunks(chunk).map(Bounds::of).collect();
        let forward = parts.iter().copied().fold(Bounds::EMPTY, Bounds::merge);
        let backward = parts
            .iter()
            .copied()
            .rev()
            .fold(Bounds::EMPTY, Bounds::merge);
        for region in Region::ALL {
            let reference = extremes(expected.region(region));
            assert_eq!(extremes(forward.region(region)), reference);
            assert_eq!(extremes(backward.region(region)), reference);
        }
    }
}
