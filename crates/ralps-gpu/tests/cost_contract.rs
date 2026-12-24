//! The fit of a fixed time plus a time per byte (P10.2). No GPU is needed.

use ralps_gpu::{CostError, LinearCost};

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1e-6 * right.abs().max(1.0)
}

#[test]
fn an_exact_line_is_recovered() {
    let samples: Vec<(u64, u64)> = [1_000_u64, 10_000, 100_000, 1_000_000]
        .into_iter()
        .flat_map(|bytes| [(bytes, 50_000 + bytes / 4); 3])
        .collect();
    let cost = LinearCost::fit(&samples).unwrap();
    assert!(close(cost.fixed_ns, 50_000.0), "{cost:?}");
    assert!(close(cost.ns_per_byte, 0.25), "{cost:?}");
    assert!(close(cost.estimate(2_000_000), 550_000.0));
    assert!(close(cost.bytes_per_second(), 4e9));
}

#[test]
fn slow_repetitions_do_not_move_the_line() {
    // Three repetitions per size; one of them is ten times slower, as when another program takes the device.
    let samples: Vec<(u64, u64)> = [4_096_u64, 65_536, 1_048_576]
        .into_iter()
        .flat_map(|bytes| {
            let time = 20_000 + bytes;
            [(bytes, time), (bytes, time * 10), (bytes, time)]
        })
        .collect();
    let cost = LinearCost::fit(&samples).unwrap();
    assert!(close(cost.fixed_ns, 20_000.0), "{cost:?}");
    assert!(close(cost.ns_per_byte, 1.0), "{cost:?}");
}

#[test]
fn an_even_number_of_repetitions_takes_the_middle_of_the_two_medians() {
    let samples = [(0, 10), (0, 20), (100, 110), (100, 130)];
    let cost = LinearCost::fit(&samples).unwrap();
    assert!(close(cost.fixed_ns, 15.0), "{cost:?}");
    assert!(close(cost.ns_per_byte, 1.05), "{cost:?}");
}

#[test]
fn a_line_needs_two_sizes_and_a_growing_time() {
    assert_eq!(
        LinearCost::fit(&[]),
        Err(CostError::TooFewSizes { sizes: 0 })
    );
    assert_eq!(
        LinearCost::fit(&[(64, 1_000), (64, 2_000)]),
        Err(CostError::TooFewSizes { sizes: 1 })
    );
    assert!(matches!(
        LinearCost::fit(&[(64, 1_000), (128, 1_000)]),
        Err(CostError::NonPositiveSlope { .. })
    ));
    assert!(matches!(
        LinearCost::fit(&[(64, 2_000), (128, 1_000)]),
        Err(CostError::NonPositiveSlope { .. })
    ));
}
