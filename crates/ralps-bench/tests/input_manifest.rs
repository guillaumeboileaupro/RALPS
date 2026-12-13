//! Checks input specifications, hashes and manifest lines (R13).

mod common;

use std::collections::BTreeSet;

use common::bits;
use ralps_bench::{
    clusters, constant, descending, duplicates, exponential, hash_keys, log_normal, log_uniform,
    multimodal, normal, pareto, uniform, zipf, Distribution, GeneratedKey, GeneratorError,
    InputSpec, Mode, Order,
};
use ralps_core::check_sorted;

/// Inputs recorded on x86-64 Linux. A difference on another platform or after a change of the
/// generators means that earlier manifests cannot be reproduced any more.
const REFERENCE: &str = include_str!("data/reference_inputs.jsonl");

const MODES: [Mode; 2] = [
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

fn spec<K>(distribution: Distribution<K>, order: Order, count: usize) -> InputSpec<K> {
    InputSpec {
        distribution,
        order,
        count,
        seed: 1,
    }
}

/// Every distribution of the benchmark protocol. These parameters only serve this test.
fn reference_specs<K: GeneratedKey>(low: K, high: K, large: K) -> Vec<InputSpec<K>> {
    const COUNT: usize = 1_000;
    let wide = Distribution::Uniform { low, high };
    let distributions = [
        wide.clone(),
        Distribution::LogUniform { low: large, high },
        Distribution::Normal {
            mean: 1e9,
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
        Distribution::Multimodal {
            modes: MODES.to_vec(),
        },
        Distribution::Duplicates {
            values: vec![low, large, high],
        },
        Distribution::Constant { key: large },
        Distribution::Clusters {
            ranges: vec![(low, low), (large, large), (large, high)],
        },
    ];
    let mut specs: Vec<_> = distributions
        .into_iter()
        .map(|distribution| spec(distribution, Order::Generated, COUNT))
        .collect();
    specs.push(spec(wide.clone(), Order::Ascending, COUNT));
    specs.push(spec(wide, Order::Descending, COUNT));
    specs
}

fn manifest_lines<K: GeneratedKey>(low: K, high: K, large: K) -> Vec<String> {
    reference_specs(low, high, large)
        .into_iter()
        .map(|spec| spec.build().unwrap().manifest_line())
        .collect()
}

#[test]
fn reference_inputs_are_reproduced() {
    let lines = [
        manifest_lines(0, u32::MAX, 1_000_000),
        manifest_lines(0, u64::MAX, 1_000_000),
        manifest_lines(i32::MIN, i32::MAX, 1_000_000),
        manifest_lines(i64::MIN, i64::MAX, 1_000_000),
        manifest_lines(f32::MIN, f32::MAX, 1e6),
        manifest_lines(f64::MIN, f64::MAX, 1e6),
    ]
    .concat();
    assert_eq!(lines.len(), 6 * 13);
    let actual = lines.join("\n") + "\n";
    if actual != REFERENCE {
        let path = concat!(env!("CARGO_TARGET_TMPDIR"), "/reference_inputs.jsonl");
        std::fs::write(path, actual).unwrap();
        panic!("the inputs differ from the reference, see {path}");
    }
    // Two equal hashes for one key type would mean that a parameter is ignored. Two types can share a
    // hash, because a positive i32 has the bits of the same u32.
    let hashes: BTreeSet<(&str, &str)> = REFERENCE
        .lines()
        .map(|line| {
            let (before, hash) = line.rsplit_once("\"sha256\":").unwrap();
            (before.split(',').nth(1).unwrap(), hash)
        })
        .collect();
    assert_eq!(hashes.len(), lines.len());
}

#[test]
fn inputs_are_the_result_of_the_named_generator() {
    fn check(distribution: Distribution<f64>, expected: Result<Vec<f64>, GeneratorError>) {
        let expected = expected.unwrap();
        for (order, keys) in [
            (Order::Generated, expected.clone()),
            (Order::Descending, descending(expected.clone())),
        ] {
            let input = spec(distribution.clone(), order, 500).build().unwrap();
            assert_eq!(bits(input.keys()), bits(&keys));
            assert_eq!(input.sha256(), hash_keys(&keys));
            assert_eq!(input.spec(), &spec(distribution.clone(), order, 500));
        }
        let input = spec(distribution, Order::Ascending, 500).build().unwrap();
        check_sorted(&expected, input.keys()).unwrap();
    }
    // Different values for each parameter, so that exchanged parameters are visible.
    check(
        Distribution::Uniform {
            low: 1.0,
            high: 3.0,
        },
        uniform(1.0, 3.0, 500, 1),
    );
    check(
        Distribution::LogUniform {
            low: 1.0,
            high: 3.0,
        },
        log_uniform(1.0, 3.0, 500, 1),
    );
    check(
        Distribution::Normal {
            mean: 1.0,
            deviation: 3.0,
        },
        normal(1.0, 3.0, 500, 1),
    );
    check(
        Distribution::LogNormal {
            log_mean: 1.0,
            log_deviation: 3.0,
        },
        log_normal(1.0, 3.0, 500, 1),
    );
    check(
        Distribution::Exponential { mean: 2.0 },
        exponential(2.0, 500, 1),
    );
    check(
        Distribution::Pareto {
            minimum: 1.0,
            shape: 3.0,
        },
        pareto(1.0, 3.0, 500, 1),
    );
    check(
        Distribution::Zipf {
            ranks: 9,
            exponent: 2.0,
        },
        zipf(9, 2.0, 500, 1),
    );
    check(
        Distribution::Multimodal {
            modes: MODES.to_vec(),
        },
        multimodal(&MODES, 500, 1),
    );
    check(
        Distribution::Duplicates {
            values: vec![1.0, 3.0],
        },
        duplicates(&[1.0, 3.0], 500, 1),
    );
    check(Distribution::Constant { key: 2.0 }, Ok(constant(2.0, 500)));
    check(
        Distribution::Clusters {
            ranges: vec![(1.0, 2.0), (5.0, 6.0)],
        },
        clusters(&[(1.0, 2.0), (5.0, 6.0)], 500, 1),
    );
}

#[test]
fn hashes_cover_the_exact_bits_in_order() {
    // Calculated with Python hashlib from struct.pack with little-endian formats.
    let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    assert_eq!(hash_keys::<u32>(&[]), empty);
    assert_eq!(
        hash_keys(&[1_u32, 0x0102_0304]),
        "cd48bd37d30164fffc22b2f6db0a7f71d0997f5eda1950950efbb3c554684576"
    );
    assert_eq!(
        hash_keys(&[-2_i64, i64::MAX]),
        "8b7b093303e2f011f71cd805f228edbf946cf84fda46dffc40afa4e065abe6e9"
    );
    assert_eq!(
        hash_keys(&[1.5_f32, -0.0]),
        "937d530fa41fcbc6164988a1952b69213dc6b6f9cdb8a939027135cf9979a710"
    );

    let keys = uniform(0_u64, u64::MAX, 20_000, 2).unwrap();
    let mut changed = keys.clone();
    changed.swap(0, 19_999);
    assert_ne!(hash_keys(&changed), hash_keys(&keys));
    // Signed zeros and NaN payloads are equal or unordered as numbers, but are different keys.
    assert_ne!(hash_keys(&[0.0_f64]), hash_keys(&[-0.0_f64]));
    let nan = |payload: u32| f32::from_bits(0x7fc0_0000 | payload);
    assert_ne!(hash_keys(&[nan(1)]), hash_keys(&[nan(2)]));
}

#[test]
fn manifest_lines_record_every_parameter_exactly() {
    let line = InputSpec {
        distribution: Distribution::Duplicates {
            values: vec![-0.0_f32, f32::NAN],
        },
        order: Order::Descending,
        count: 0,
        seed: u64::MAX,
    }
    .build()
    .unwrap()
    .manifest_line();
    let expected = concat!(
        r#"{"format":1,"dtype":"f32","count":0,"seed":"18446744073709551615","#,
        r#""order":"descending","distribution":{"name":"duplicates","#,
        r#""values":["0x80000000","0x7fc00000"]},"sha256":"#,
        r#""e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"}"#,
    );
    assert_eq!(line, expected);

    // Numbers keep all their digits and never use a form that JSON does not allow.
    let mean = 0.1 + 0.2;
    let distribution = Distribution::<f64>::Normal {
        mean,
        deviation: f64::from_bits(1),
    };
    let line = spec(distribution, Order::Generated, 0)
        .build()
        .unwrap()
        .manifest_line();
    assert!(
        line.contains(r#""mean":0.30000000000000004,"deviation":5e-324}"#),
        "{line}"
    );
}

#[test]
fn invalid_specifications_give_the_error_of_the_generator() {
    let build = |distribution| {
        spec::<u32>(distribution, Order::Ascending, 1)
            .build()
            .map(|_| ())
    };
    assert_eq!(
        build(Distribution::Uniform { low: 2, high: 1 }),
        Err(GeneratorError::ReversedBounds)
    );
    assert_eq!(
        build(Distribution::Duplicates { values: Vec::new() }),
        Err(GeneratorError::NothingToChoose)
    );
}
