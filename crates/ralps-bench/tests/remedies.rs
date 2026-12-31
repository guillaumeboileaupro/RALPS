//! Checks the settings of `--remedies` (P13.5): the presortedness check of P13.1 and the measured standard size of
//! P13.2 are on, the sample grid of P13.3 is off, every other setting is the default one, and the sorts stay equal
//! to `reference_sort`.

use std::num::NonZeroUsize;

use ralps_core::{reference_sort, sort_block, LeafReason};

#[path = "../src/bin/common/mod.rs"]
mod bench_common;

use bench_common::{settings, with_remedies, REMEDY_GLOBAL_LEAF_KEYS};

fn processors() -> NonZeroUsize {
    NonZeroUsize::new(12).unwrap()
}

#[test]
fn the_remedies_change_only_their_own_settings() {
    let default = settings(processors()).unwrap();
    let remedies = with_remedies(default);
    assert!(remedies.detect_presorted);
    assert_eq!(
        remedies.standard_max_keys,
        ralps_cpu::MEASURED_STANDARD_MAX_KEYS
    );
    assert!(!remedies.sampled_splitters);
    let restored = ralps_core::BlockSettings {
        detect_presorted: default.detect_presorted,
        standard_max_keys: default.standard_max_keys,
        ..remedies
    };
    assert_eq!(restored, default);
    assert!(!default.detect_presorted && default.standard_max_keys == 0);
    assert_eq!(REMEDY_GLOBAL_LEAF_KEYS, 16_384);
}

#[test]
fn each_remedy_gives_its_leaf_and_the_reference_output() {
    let remedies = with_remedies(settings(processors()).unwrap());
    let small: Vec<u64> = (0..50_000_u64)
        .map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .collect();
    let ascending: Vec<u64> = (0..200_000_u64).map(|i| i * 3).collect();
    let descending: Vec<u64> = ascending.iter().rev().copied().collect();
    let spread: Vec<u64> = (0..200_000_u64)
        .map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .collect();
    for (keys, reason) in [
        (&small, Some(LeafReason::Standard)),
        (&ascending, Some(LeafReason::Sorted)),
        (&descending, Some(LeafReason::Reversed)),
        (&spread, None),
    ] {
        let mut sorted = keys.clone();
        let mut leaves = Vec::new();
        sort_block(&mut sorted, &remedies, |leaf| leaves.push(leaf)).unwrap();
        let mut expected = keys.clone();
        reference_sort(&mut expected);
        assert_eq!(sorted, expected);
        match reason {
            Some(reason) => assert_eq!((leaves.len(), leaves[0].reason), (1, reason)),
            None => assert!(leaves.len() > 1),
        }
    }
}
