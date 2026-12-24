//! The residency of the keys of a block, compared with a model of one flag per key and side (P10.1). No GPU is
//! needed.

// A list of one range is a list of ranges, not a range of values.
#![allow(clippy::single_range_in_vec_init)]

use std::ops::Range;

use ralps_gpu::{RangeSet, Residency, ResidencyError, Side};

/// One flag per key and side: the independent oracle.
struct Model {
    host: Vec<bool>,
    device: Vec<bool>,
}

impl Model {
    fn flags(&self, side: Side) -> &[bool] {
        match side {
            Side::Host => &self.host,
            Side::Device => &self.device,
        }
    }

    /// The maximal runs of `range` where the flag of `side` is false.
    fn stale(&self, side: Side, range: Range<usize>) -> Vec<Range<usize>> {
        let flags = self.flags(side);
        let mut parts: Vec<Range<usize>> = Vec::new();
        for key in range {
            if !flags[key] {
                match parts.last_mut() {
                    Some(last) if last.end == key => last.end = key + 1,
                    _ => parts.push(key..key + 1),
                }
            }
        }
        parts
    }
}

fn sequence(seed: u64) -> impl FnMut(u64) -> u64 {
    let mut state = seed;
    move |bound| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % bound
    }
}

fn expanded(set: &RangeSet, len: usize) -> Vec<bool> {
    let mut flags = vec![false; len];
    for range in set.ranges() {
        flags[range.clone()].fill(true);
    }
    flags
}

#[test]
fn random_operations_match_one_flag_per_key() {
    for seed in 0..20 {
        let mut next = sequence(seed);
        let len = 1 + next(300) as usize;
        let mut residency = Residency::on_host(len);
        let mut model = Model {
            host: vec![true; len],
            device: vec![false; len],
        };
        for _ in 0..400 {
            let start = next(len as u64 + 1) as usize;
            let end = start + next((len - start) as u64 + 1) as usize;
            let side = if next(2) == 0 {
                Side::Host
            } else {
                Side::Device
            };
            let range = start..end;
            match next(3) {
                0 => {
                    let expected = model.stale(side, range.clone());
                    assert_eq!(
                        residency.stale(side, range).unwrap(),
                        expected,
                        "seed {seed}"
                    );
                }
                1 => {
                    let other = match side {
                        Side::Host => Side::Device,
                        Side::Device => Side::Host,
                    };
                    let readable = model.flags(other)[range.clone()].iter().all(|&flag| flag);
                    let result = residency.copied_to(side, range.clone());
                    assert_eq!(
                        result.is_ok(),
                        readable,
                        "seed {seed}: copy {range:?} to {side:?}"
                    );
                    if readable {
                        let flags = match side {
                            Side::Host => &mut model.host,
                            Side::Device => &mut model.device,
                        };
                        flags[range].fill(true);
                    } else {
                        let first = model.stale(other, range).remove(0);
                        assert_eq!(
                            result,
                            Err(ResidencyError::Stale {
                                from: other,
                                range: first
                            })
                        );
                    }
                }
                _ => {
                    residency.written(side, range.clone()).unwrap();
                    let (target, other) = match side {
                        Side::Host => (&mut model.host, &mut model.device),
                        Side::Device => (&mut model.device, &mut model.host),
                    };
                    target[range.clone()].fill(true);
                    other[range].fill(false);
                }
            }
            for side in [Side::Host, Side::Device] {
                let set = residency.current(side);
                assert_eq!(expanded(set, len), model.flags(side), "seed {seed}");
                // Disjoint, nonempty, ascending and not adjacent.
                for pair in set.ranges().windows(2) {
                    assert!(pair[0].end < pair[1].start, "{:?}", set.ranges());
                }
                assert!(set.ranges().iter().all(|range| !range.is_empty()));
            }
            // Every key stays current somewhere.
            assert!((0..len).all(|key| model.host[key] || model.device[key]));
        }
    }
}

#[test]
fn a_new_block_is_current_on_the_host_only() {
    let residency = Residency::on_host(10);
    assert_eq!(residency.stale(Side::Device, 0..10), Ok(vec![0..10]));
    assert_eq!(residency.stale(Side::Host, 0..10), Ok(vec![]));
    assert_eq!(residency.stale(Side::Device, 4..4), Ok(vec![]));
    let empty = Residency::on_host(0);
    assert!(empty.is_empty());
    assert_eq!(empty.stale(Side::Device, 0..0), Ok(vec![]));
}

#[test]
fn ranges_outside_the_keys_are_refused_and_change_nothing() {
    let mut residency = Residency::on_host(10);
    let before = residency.clone();
    let outside = ResidencyError::OutOfBounds {
        range: 8..11,
        len: 10,
    };
    assert_eq!(residency.stale(Side::Device, 8..11), Err(outside.clone()));
    assert_eq!(
        residency.copied_to(Side::Device, 8..11),
        Err(outside.clone())
    );
    assert_eq!(residency.written(Side::Host, 8..11), Err(outside));
    #[allow(clippy::reversed_empty_ranges)]
    let reversed = 5..3;
    assert!(matches!(
        residency.written(Side::Device, reversed),
        Err(ResidencyError::OutOfBounds { .. })
    ));
    assert_eq!(residency, before);
}

#[test]
fn a_copy_from_a_stale_side_is_refused() {
    let mut residency = Residency::on_host(10);
    // Nothing is on the device yet, so nothing can be read back.
    assert_eq!(
        residency.copied_to(Side::Host, 2..5),
        Err(ResidencyError::Stale {
            from: Side::Device,
            range: 2..5
        })
    );
    residency.copied_to(Side::Device, 0..10).unwrap();
    residency.written(Side::Device, 3..6).unwrap();
    // The host copy of 3..6 is stale: a new upload would overwrite the result of the device.
    let before = residency.clone();
    assert_eq!(
        residency.copied_to(Side::Device, 0..10),
        Err(ResidencyError::Stale {
            from: Side::Host,
            range: 3..6
        })
    );
    assert_eq!(residency, before);
    assert_eq!(residency.stale(Side::Host, 0..10), Ok(vec![3..6]));
    residency.copied_to(Side::Host, 3..6).unwrap();
    assert_eq!(residency.stale(Side::Host, 0..10), Ok(vec![]));
}

#[test]
fn range_sets_merge_touching_ranges_and_split_on_removal() {
    let mut set = RangeSet::default();
    set.insert(5..8);
    set.insert(0..2);
    set.insert(2..5);
    assert_eq!(set.ranges(), [0..8]);
    set.insert(10..12);
    set.insert(3..3);
    assert_eq!(set.ranges(), [0..8, 10..12]);
    assert_eq!(set.len(), 10);
    set.remove(4..11);
    assert_eq!(set.ranges(), [0..4, 11..12]);
    assert_eq!(set.missing(0..13), [4..11, 12..13]);
    assert!(set.covers(1..3));
    assert!(!set.covers(3..5));
    set.remove(0..20);
    assert!(set.is_empty());
}
