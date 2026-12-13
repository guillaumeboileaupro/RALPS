//! Compares the grids and histograms with an independent membership oracle (R04, R05, Lemmas 1 and 2).
//!
//! The oracle only reads the stored boundaries. It has its own key order, regions and bounds, and it
//! tests the interval definition of METHOD.md, Section 4, on every cell. It does not use
//! `SortKey::total_order`, `SortKey::region`, `Bounds` or a search.

use std::collections::BTreeSet;

use ralps_bench::{uniform, Distribution, GeneratedKey, InputSpec, Mode, Order};
use ralps_core::{
    BlockGrid, Bounds, ContractViolation, Histogram, Region, SortConfig, SortParameters,
};

/// Independent key order: an integer rank that grows with the key.
trait OracleKey: GeneratedKey {
    fn rank(self) -> i128;
    fn from_rank(rank: i128) -> Option<Self>;
    /// Position of the region of this rank in the order of METHOD.md, Section 10.
    fn oracle_region(rank: i128) -> usize;
    fn from_raw(raw: u64) -> Self;
}

macro_rules! integer_oracle {
    ($($key:ty),*) => {$(
        impl OracleKey for $key {
            fn rank(self) -> i128 {
                i128::from(self)
            }

            fn from_rank(rank: i128) -> Option<Self> {
                Self::try_from(rank).ok()
            }

            fn oracle_region(rank: i128) -> usize {
                match rank {
                    ..=-1 => 2,
                    0 => 3,
                    1.. => 4,
                }
            }

            fn from_raw(raw: u64) -> Self {
                raw as Self
            }
        }
    )*};
}

macro_rules! float_oracle {
    ($key:ty, $bits:ty, $infinity:expr) => {
        impl OracleKey for $key {
            /// Positive encodings count up from zero. Negative encodings count down from -1.
            fn rank(self) -> i128 {
                let half = i128::from(<$bits>::MAX / 2) + 1;
                let bits = i128::from(self.to_bits());
                if bits < half {
                    bits
                } else {
                    half - 1 - bits
                }
            }

            fn from_rank(rank: i128) -> Option<Self> {
                let half = i128::from(<$bits>::MAX / 2) + 1;
                let bits = if rank >= 0 { rank } else { half - 1 - rank };
                let is_valid = (-half..half).contains(&rank);
                is_valid.then(|| Self::from_bits(bits as $bits))
            }

            fn oracle_region(rank: i128) -> usize {
                let infinity: i128 = $infinity;
                let magnitude = if rank >= 0 { rank } else { -1 - rank };
                let distance = if magnitude == 0 {
                    0
                } else if magnitude < infinity {
                    1
                } else if magnitude == infinity {
                    2
                } else {
                    3
                };
                if rank >= 0 {
                    3 + distance
                } else {
                    3 - distance
                }
            }

            fn from_raw(raw: u64) -> Self {
                Self::from_bits(raw as $bits)
            }
        }
    };
}

integer_oracle!(u32, u64, i32, i64);
float_oracle!(f32, u32, 0x7f80_0000);
float_oracle!(f64, u64, 0x7ff0_0000_0000_0000);

/// One cell as an interval of ranks.
struct Cell {
    low: i128,
    high: i128,
    includes_high: bool,
}

impl Cell {
    fn contains(&self, rank: i128) -> bool {
        self.low <= rank && (rank < self.high || self.includes_high && rank == self.high)
    }
}

/// Read the cells of a grid, and check its structure against the keys of the block.
fn oracle_cells<K: OracleKey>(grid: &BlockGrid<K>, ranks: &[i128]) -> Vec<Cell> {
    let mut cells = Vec::new();
    for (index, region) in Region::ALL.into_iter().enumerate() {
        let of_region = || {
            ranks
                .iter()
                .filter(|&&rank| K::oracle_region(rank) == index)
        };
        let Some(stored) = grid.region(region) else {
            assert_eq!(of_region().count(), 0, "{region:?} has keys but no grid");
            continue;
        };
        let (low, high) = (stored.range().min().rank(), stored.range().max().rank());
        assert_eq!(Some(&low), of_region().min());
        assert_eq!(Some(&high), of_region().max());

        let mut boundaries = vec![low];
        boundaries.extend(stored.interior().iter().map(|key| key.rank()));
        if high > low {
            boundaries.push(high);
        }
        assert!(
            boundaries.windows(2).all(|pair| pair[0] < pair[1]),
            "{boundaries:?}"
        );
        if boundaries.len() == 1 {
            cells.push(Cell {
                low,
                high,
                includes_high: true,
            });
        }
        for pair in boundaries.windows(2) {
            cells.push(Cell {
                low: pair[0],
                high: pair[1],
                includes_high: pair[1] == high,
            });
        }
    }
    cells
}

/// Test every cell. Two cells that contain the same key are an error.
fn oracle_cell(cells: &[Cell], rank: i128) -> Option<usize> {
    let mut containing = (0..cells.len()).filter(|&index| cells[index].contains(rank));
    let cell = containing.next();
    assert_eq!(containing.next(), None, "{rank} is in two cells");
    cell
}

fn check_grid<K: OracleKey>(grid: &BlockGrid<K>, keys: &[K]) -> Histogram {
    let ranks: Vec<i128> = keys.iter().map(|key| key.rank()).collect();
    let cells = oracle_cells(grid, &ranks);
    assert_eq!(grid.cell_count(), cells.len());

    let mut counts = vec![0; cells.len()];
    for &rank in &ranks {
        counts[oracle_cell(&cells, rank).expect("every key has a cell")] += 1;
    }
    let histogram = Histogram::count(grid, keys).unwrap();
    assert_eq!(histogram.counts(), counts);

    // Keys next to a boundary, also when they are not in the block or are outside every region range.
    let edges = cells.iter().flat_map(|cell| [cell.low, cell.high]);
    for rank in edges.flat_map(|edge| [edge - 1, edge, edge + 1]) {
        let Some(key) = K::from_rank(rank) else {
            continue;
        };
        assert_eq!(key.rank(), rank);
        let expected = oracle_cell(&cells, rank).ok_or(ContractViolation::KeyOutsideBounds);
        assert_eq!(grid.cell_of(key), expected, "{key:?}");
    }
    histogram
}

fn interior_ranks<K: OracleKey>(grid: &BlockGrid<K>) -> BTreeSet<i128> {
    Region::ALL
        .into_iter()
        .filter_map(|region| grid.region(region))
        .flat_map(|grid| grid.interior().iter().map(|key| key.rank()))
        .collect()
}

fn config(grid_intervals: usize) -> SortConfig {
    let parameters = SortParameters {
        grid_intervals,
        ..SortParameters::default()
    };
    parameters.validate().unwrap()
}

fn check_block<K: OracleKey>(keys: &[K], intervals: usize) {
    let (bounds, config) = (Bounds::of(keys), config(intervals));
    let union = BlockGrid::union(&bounds, &config);
    let linear = BlockGrid::linear(&bounds, &config);
    let geometric = BlockGrid::geometric(&bounds, &config);
    let histogram = check_grid(&union, keys);
    for grid in [&linear, &geometric] {
        let marginal = histogram.marginal(&union, grid).unwrap();
        assert_eq!(marginal, check_grid(grid, keys));
    }
    let both = &interior_ranks(&linear) | &interior_ranks(&geometric);
    assert_eq!(interior_ranks(&union), both);
}

#[test]
fn oracle_order_agrees_with_known_keys() {
    fn check<K: OracleKey>(ascending: &[(K, usize)]) {
        let ranks: Vec<i128> = ascending.iter().map(|(key, _)| key.rank()).collect();
        assert!(ranks.windows(2).all(|pair| pair[0] < pair[1]), "{ranks:?}");
        for (&(key, region), rank) in ascending.iter().zip(ranks) {
            assert_eq!(K::oracle_region(rank), region, "{key:?}");
            assert_eq!(K::from_rank(rank).unwrap().key_bits(), key.key_bits());
        }
    }
    check(&[(i32::MIN, 2), (-1, 2), (0, 3), (1, 4), (i32::MAX, 4)]);
    check(&[(0, 3), (1, 4), (u64::MAX, 4)]);
    // The order of R01: a quiet NaN has more extreme bits than a signaling NaN.
    check(&[
        (f64::from_bits(u64::MAX), 0),
        (f64::from_bits(0xfff8_0000_0000_0000), 0),
        (f64::from_bits(0xfff0_0000_0000_0001), 0),
        (f64::NEG_INFINITY, 1),
        (f64::MIN, 2),
        (-f64::from_bits(1), 2),
        (-0.0, 3),
        (0.0, 3),
        (f64::from_bits(1), 4),
        (f64::MAX, 4),
        (f64::INFINITY, 5),
        (f64::from_bits(0x7ff0_0000_0000_0001), 6),
        (f64::from_bits(0x7ff8_0000_0000_0000), 6),
    ]);
    assert!(u32::from_rank(-1).is_none());
    assert!(f32::from_rank(1 << 31).is_none());
}

#[test]
fn membership_matches_the_oracle_for_every_distribution() {
    fn check<K: OracleKey>(low: K, high: K, large: K) {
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
        for distribution in [
            Distribution::Uniform { low, high },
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
            // The order of the keys does not change bounds or counts, so one order is enough here.
            let spec = InputSpec {
                distribution,
                order: Order::Generated,
                count: 1_000,
                seed: 5,
            };
            let input = spec.build().unwrap();
            for intervals in [2, 7, 256] {
                check_block(input.keys(), intervals);
            }
        }
    }
    check(0, u32::MAX, 1_000_000);
    check(0, u64::MAX, 1_000_000);
    check(i32::MIN, i32::MAX, 1_000_000);
    check(i64::MIN, i64::MAX, 1_000_000);
    check(f32::MIN, f32::MAX, 1e6);
    check(f64::MIN, f64::MAX, 1e6);
}

#[test]
fn membership_matches_the_oracle_for_random_encodings() {
    fn check<K: OracleKey>() {
        for seed in 0..60 {
            let raw = uniform(0, u64::MAX, 40, seed).unwrap();
            let mut keys: Vec<K> = raw.iter().map(|&raw| K::from_raw(raw)).collect();
            // Small encodings are small integers, zeros and subnormals.
            keys.extend(raw.iter().map(|raw| K::from_raw(raw >> 60)));
            // The largest positive encodings include infinities and NaNs of both float types.
            let special = [
                0x7f80_0000,
                0xff80_0000,
                0x7ff0_0000_0000_0000,
                0xfff0_0000_0000_0000,
            ];
            keys.extend(
                raw.iter()
                    .zip(special)
                    .map(|(raw, high)| K::from_raw(high | raw >> 63)),
            );
            let intervals = 2 + seed as usize % 19;
            check_block(&keys, intervals);
            // Short blocks have empty, constant and very narrow regions.
            for size in 0..6 {
                check_block(&keys[38..38 + size], intervals);
            }
        }
    }
    check::<u32>();
    check::<u64>();
    check::<i32>();
    check::<i64>();
    check::<f32>();
    check::<f64>();
}
