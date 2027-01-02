//! Checks the parallel samplesort (P14.1).

use std::num::NonZeroUsize;

use ralps_core::{reference_sort, BlockSettings, CostModel, MemoryBudget, SortKey, SortParameters};
use ralps_cpu::{samplesort, CpuPool, SampleStats, SAMPLE_BUCKETS, SAMPLE_MIN_KEYS};

/// More keys than one bucket of the smallest split may hold, so that the split runs.
const KEYS: usize = 4 * SAMPLE_MIN_KEYS + 1_234;

fn pool(workers: usize) -> CpuPool {
    CpuPool::new(NonZeroUsize::new(workers).unwrap()).unwrap()
}

fn settings() -> BlockSettings {
    let parameters = SortParameters {
        max_depth: 8,
        ..SortParameters::default()
    };
    BlockSettings {
        config: parameters.validate().unwrap(),
        model: CostModel::default(),
        overdecomposition: NonZeroUsize::MIN,
        tolerance_percent: 10,
        fallback: None,
        budget: MemoryBudget::Unlimited,
        detect_presorted: false,
        standard_max_keys: 0,
        sampled_splitters: false,
    }
}

fn random(seed: u64, count: usize) -> Vec<u64> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let mixed = state ^ (state >> 29);
            mixed.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        })
        .collect()
}

/// Sort a copy with the samplesort and with the reference, and compare the bits.
fn check<K: SortKey>(keys: &[K], workers: usize, settings: &BlockSettings) -> SampleStats {
    let mut sorted = keys.to_vec();
    let stats = samplesort(&pool(workers), &mut sorted, settings).unwrap();
    let mut expected = keys.to_vec();
    reference_sort(&mut expected);
    let bits = |keys: &[K]| keys.iter().map(|key| key.key_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&sorted), bits(&expected), "{workers} workers");
    stats
}

fn distributions() -> Vec<(&'static str, Vec<u64>)> {
    let uniform = random(1, KEYS);
    let few = uniform.iter().map(|key| key % 1_000).collect();
    let two = uniform.iter().map(|key| key % 2).collect();
    // One key in three is 0, and the others are spread: the bucket of 0 is far above its share.
    let heavy = uniform
        .iter()
        .enumerate()
        .map(|(index, &key)| if index % 3 == 0 { 0 } else { key })
        .collect();
    // Powers of a small base: many repeated keys at every scale, as in a Zipf law.
    let zipf = uniform
        .iter()
        .map(|key| 1_u64 << (key.leading_zeros() % 64))
        .collect();
    let sorted: Vec<u64> = (0..KEYS as u64).map(|key| key * 3).collect();
    let reverse = sorted.iter().rev().copied().collect();
    // A period equal to the sample stride: a regular sample sees one key only.
    let stride = KEYS / (SAMPLE_BUCKETS * 16);
    let periodic = (0..KEYS)
        .map(|index| {
            if index % stride == 0 {
                5
            } else {
                uniform[index]
            }
        })
        .collect();
    // The sampled keys are spread, and the others are between two adjacent splitters: the first split puts
    // them in one bucket, whose own sample is spread again.
    let narrow = (0..KEYS)
        .map(|index| {
            if index % stride == 0 {
                uniform[index]
            } else {
                (1 << 63) + uniform[index] % (1 << 20)
            }
        })
        .collect();
    vec![
        ("uniform", uniform),
        ("narrow", narrow),
        ("few distinct", few),
        ("two distinct", two),
        ("heavy", heavy),
        ("zipf", zipf),
        ("sorted", sorted),
        ("reverse", reverse),
        ("constant", vec![42; KEYS]),
        ("periodic", periodic),
    ]
}

#[test]
fn every_distribution_gives_the_bits_of_the_reference_for_every_number_of_workers() {
    for (name, keys) in distributions() {
        for workers in [1, 2, 4, 7] {
            let stats = check(&keys, workers, &settings());
            assert!(stats.leaves >= 1, "{name}");
        }
    }
}

#[test]
fn spread_keys_are_split_and_a_bucket_far_above_its_share_is_split_again() {
    let distributions = distributions();
    let keys = |name| &distributions.iter().find(|(n, _)| *n == name).unwrap().1;
    let uniform = check(keys("uniform"), 4, &settings());
    assert_eq!(uniform.splits, 1);
    assert!(uniform.leaves > SAMPLE_BUCKETS / 2, "{uniform:?}");
    assert_eq!(uniform.equal_buckets, 0, "{uniform:?}");
    // A third of the keys are 0: 0 is a frequent splitter, and its keys are one equality bucket.
    let heavy = check(keys("heavy"), 4, &settings());
    assert_eq!(heavy.splits, 1, "{heavy:?}");
    assert_eq!(heavy.equal_buckets, 1, "{heavy:?}");
    // Both keys are frequent: two equality buckets, and no other bucket has keys.
    assert_eq!(
        check(keys("two distinct"), 4, &settings()),
        SampleStats {
            splits: 1,
            leaves: 2,
            equal_buckets: 2
        }
    );
    let zipf = check(keys("zipf"), 4, &settings());
    assert!(zipf.equal_buckets >= 2, "{zipf:?}");
    let narrow = check(keys("narrow"), 4, &settings());
    assert_eq!(narrow.splits, 2, "{narrow:?}");
    // A regular sample of the periodic keys is constant: no split.
    assert_eq!(
        check(keys("periodic"), 4, &settings()),
        SampleStats {
            splits: 0,
            leaves: 1,
            equal_buckets: 0
        }
    );
    assert_eq!(check(&vec![42_u64; KEYS], 4, &settings()).splits, 0);
}

#[test]
fn hard_floats_keep_the_bits_of_the_reference() {
    let specials = [
        f64::NAN,
        -f64::NAN,
        f64::from_bits(0x7FF0_0000_0000_0001),
        f64::from_bits(0xFFF8_0000_0000_0123),
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE / 4.0,
        -f64::MIN_POSITIVE / 8.0,
        f64::MAX,
        f64::MIN,
    ];
    let keys: Vec<f64> = random(2, KEYS)
        .into_iter()
        .enumerate()
        .map(|(index, bits)| match index % 3 {
            0 => specials[index / 3 % specials.len()],
            1 => f64::from_bits(bits),
            _ => (bits % 1_000) as f64 - 500.0,
        })
        .collect();
    for workers in [1, 3] {
        check(&keys, workers, &settings());
    }
    let signed: Vec<i64> = random(3, KEYS)
        .into_iter()
        .map(|bits| bits as i64)
        .collect();
    check(&signed, 2, &settings());
    let small: Vec<f32> = random(4, KEYS)
        .into_iter()
        .map(|bits| f32::from_bits(bits as u32))
        .collect();
    check(&small, 2, &settings());
}

#[test]
fn small_blocks_empty_blocks_and_the_depth_bound_use_the_reference() {
    for count in [0, 1, 2, 1_000, SAMPLE_MIN_KEYS] {
        let stats = check(&random(5, count), 2, &settings());
        assert_eq!(
            stats,
            SampleStats {
                splits: 0,
                leaves: 1,
                equal_buckets: 0
            },
            "{count} keys"
        );
    }
    let mut flat = settings();
    flat.config = SortParameters {
        max_depth: 0,
        ..SortParameters::default()
    }
    .validate()
    .unwrap();
    assert_eq!(check(&random(6, KEYS), 2, &flat).splits, 0);
}

#[test]
fn the_remedies_and_the_budget_decide_before_the_split() {
    let keys = random(7, KEYS);
    let mut standard = settings();
    standard.standard_max_keys = KEYS;
    assert_eq!(check(&keys, 2, &standard).splits, 0);
    let mut presorted = settings();
    presorted.detect_presorted = true;
    let ascending: Vec<u64> = (0..KEYS as u64).collect();
    let descending: Vec<u64> = ascending.iter().rev().copied().collect();
    assert_eq!(check(&ascending, 2, &presorted).splits, 0);
    assert_eq!(check(&descending, 2, &presorted).splits, 0);
    assert_eq!(check(&keys, 2, &presorted).splits, 1);
    let mut tight = settings();
    tight.budget = MemoryBudget::Bytes(KEYS * 8 - 1);
    assert_eq!(check(&keys, 2, &tight).splits, 0);
    tight.budget = MemoryBudget::Bytes(KEYS * 8);
    assert_eq!(check(&keys, 2, &tight).splits, 1);
}

#[test]
fn frequent_floats_keep_their_bits_in_equality_buckets() {
    // Frequent NaN payloads of both signs and both zeros, and spread floats between them.
    let frequent = [
        f64::from_bits(0x7FF8_0000_0000_0001),
        f64::from_bits(0xFFF8_0000_0000_0002),
        -0.0,
        0.0,
        1.5,
    ];
    let keys: Vec<f64> = random(8, KEYS)
        .into_iter()
        .enumerate()
        .map(|(index, bits)| match index % 4 {
            0 => frequent[index / 4 % frequent.len()],
            _ => (bits >> 11) as f64 - (1_u64 << 52) as f64,
        })
        .collect();
    for workers in [1, 3] {
        let stats = check(&keys, workers, &settings());
        // Each frequent float has its own equality bucket: -0.0 and 0.0 are distinct keys.
        assert_eq!(stats.equal_buckets, frequent.len(), "{stats:?}");
    }
}
