//! Counts the keys of every protocol distribution in the union, linear and geometric grids (R04).
//!
//! This test is here because `ralps-core` must not depend on the generators.

use ralps_bench::{ascending, Distribution, GeneratedKey, InputSpec, Mode, Order};
use ralps_core::{BlockGrid, Bounds, Histogram, Region, SortKey, SortParameters};

const COUNT: usize = 20_000;

/// Count each cell with two searches of its boundaries in the sorted keys. This calculation does not
/// look for the cell of a key.
fn counts_from_sorted_keys<K: SortKey>(grid: &BlockGrid<K>, sorted: &[K]) -> Vec<u64> {
    let mut starts = Vec::new();
    for region in Region::ALL {
        if let Some(grid) = grid.region(region) {
            starts.push(grid.range().min());
            starts.extend(grid.interior());
        }
    }
    let mut positions: Vec<usize> = starts
        .iter()
        .map(|start| sorted.partition_point(|key| key.total_order(start).is_lt()))
        .collect();
    positions.push(sorted.len());
    positions
        .windows(2)
        .map(|pair| (pair[1] - pair[0]) as u64)
        .collect()
}

fn check<K: GeneratedKey>(distribution: Distribution<K>, order: Order) {
    let spec = InputSpec {
        distribution,
        order,
        count: COUNT,
        seed: 3,
    };
    let name = format!("{:?} {order:?}", spec.distribution);
    let input = spec.build().unwrap();
    let keys = input.keys();
    let sorted = ascending(keys.to_vec());
    for grid_intervals in [2, 16, 256] {
        let parameters = SortParameters {
            grid_intervals,
            ..SortParameters::default()
        };
        let (bounds, config) = (Bounds::of(keys), parameters.validate().unwrap());
        let union = BlockGrid::union(&bounds, &config);
        let histogram = Histogram::count(&union, keys).unwrap();
        assert_eq!(
            histogram.counts(),
            counts_from_sorted_keys(&union, &sorted),
            "{name}"
        );
        assert_eq!(histogram.total(), Ok(COUNT as u64), "{name}");
        for grid in [
            BlockGrid::linear(&bounds, &config),
            BlockGrid::geometric(&bounds, &config),
        ] {
            let marginal = histogram.marginal(&union, &grid).unwrap();
            assert_eq!(
                marginal.counts(),
                counts_from_sorted_keys(&grid, &sorted),
                "{name}"
            );
        }
    }
}

fn check_type<K: GeneratedKey>(low: K, high: K, large: K) {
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
        check(wide.clone(), order);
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
        check(distribution, Order::Generated);
    }
}

#[test]
fn counts_are_exact_for_every_distribution() {
    check_type(0, u32::MAX, 1_000_000);
    check_type(0, u64::MAX, 1_000_000);
    check_type(i32::MIN, i32::MAX, 1_000_000);
    check_type(i64::MIN, i64::MAX, 1_000_000);
    check_type(f32::MIN, f32::MAX, 1e6);
    check_type(f64::MIN, f64::MAX, 1e6);
}

#[test]
fn counts_are_exact_for_special_float_keys() {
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
    check(Distribution::Duplicates { values }, Order::Generated);
}
