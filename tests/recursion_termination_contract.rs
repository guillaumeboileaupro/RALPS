//! Executable checks for R08 and Lemmas 5 to 7 of METHOD.md.
//! The recursion below is a sequential test reference, not the production sort.

/// Return candidate interior boundaries for a node with bounds `low < high`.
type Grid = fn(low: u64, high: u64) -> Vec<u64>;

#[derive(Clone, Copy)]
struct Config {
    grid: Grid,
    max_depth: usize,
    savings: f64,
    cost: f64,
}

#[derive(Debug, Default, PartialEq)]
struct Stats {
    splits: usize,
    nodes: usize,
    depth: usize,
    leaf_sorts: usize,
}

fn config(grid: Grid) -> Config {
    Config {
        grid,
        max_depth: usize::MAX,
        savings: 1.0,
        cost: 0.0,
    }
}

fn split(keys: &[u64], low: u64, high: u64, grid: Grid) -> Vec<Vec<u64>> {
    let mut edges = grid(low, high);
    edges.retain(|&edge| low < edge && edge < high);
    edges.sort_unstable();
    edges.dedup();
    let mut bins = vec![Vec::new(); edges.len() + 1];
    for &key in keys {
        bins[edges.partition_point(|&edge| edge <= key)].push(key);
    }
    // Lemma 6: local bounds place keys in both the first and the last bin.
    assert!(!bins[0].is_empty() && !bins[edges.len()].is_empty());
    bins
}

fn process(keys: &mut [u64], depth: usize, config: Config, stats: &mut Stats) {
    stats.nodes += 1;
    stats.depth = stats.depth.max(depth);
    let (Some(&low), Some(&high)) = (keys.iter().min(), keys.iter().max()) else {
        return;
    };
    if low == high {
        return;
    }
    if depth < config.max_depth {
        let bins = split(keys, low, high, config.grid);
        let progress = bins.iter().all(|bin| bin.len() < keys.len());
        assert_eq!(progress, bins.len() > 1);
        if progress && config.savings > config.cost {
            stats.splits += 1;
            let mut rest = keys;
            for bin in bins.iter().filter(|bin| !bin.is_empty()) {
                let (child, tail) = rest.split_at_mut(bin.len());
                child.copy_from_slice(bin);
                process(child, depth + 1, config, stats);
                rest = tail;
            }
            return;
        }
    }
    stats.leaf_sorts += 1;
    keys.sort_unstable();
}

/// Run the reference, compare it with the standard sort and check the bounds of Lemma 5.
fn run(input: &[u64], config: Config) -> Stats {
    let mut output = input.to_vec();
    let mut stats = Stats::default();
    process(&mut output, 0, config, &mut stats);

    let mut expected = input.to_vec();
    expected.sort_unstable();
    assert_eq!(output, expected);

    let count = input.len().max(1);
    assert!(stats.depth <= config.max_depth.min(count - 1));
    assert!(stats.splits < count);
    assert!(stats.nodes < 2 * count);
    stats
}

fn linear<const BINS: u128>(low: u64, high: u64) -> Vec<u64> {
    let width = u128::from(high - low);
    let edge = |i| low + u64::try_from(width * i / BINS).unwrap();
    (1..BINS).map(edge).collect()
}

/// Isolate the smallest key, as an adversarial coalescing could do.
fn peel(low: u64, _high: u64) -> Vec<u64> {
    vec![low + 1]
}

fn no_candidate(_low: u64, _high: u64) -> Vec<u64> {
    vec![]
}

/// Return only boundaries that clipping must remove.
fn rounded_outside(low: u64, high: u64) -> Vec<u64> {
    vec![low.saturating_sub(1), low, high, high.saturating_add(1)]
}

#[test]
fn every_small_input_terminates_for_every_grid_and_limit() {
    const VALUES: u64 = 4;
    let grids: [Grid; 5] = [
        linear::<2>,
        linear::<3>,
        peel,
        no_candidate,
        rounded_outside,
    ];
    for length in 0..=6 {
        for code in 0..VALUES.pow(length) {
            let input: Vec<u64> = (0..length).map(|i| code / VALUES.pow(i) % VALUES).collect();
            for grid in grids {
                for max_depth in [0, 1, usize::MAX] {
                    run(
                        &input,
                        Config {
                            max_depth,
                            ..config(grid)
                        },
                    );
                }
            }
        }
    }
}

#[test]
fn peeling_reaches_the_bound_and_the_depth_limit_stops_it() {
    // Gaps leave an interior boundary in every pair; consecutive keys would stop one level early.
    let input: Vec<u64> = (0..200).rev().map(|key| 2 * key).collect();
    let unlimited = run(&input, config(peel));
    assert_eq!(
        (unlimited.depth, unlimited.splits, unlimited.nodes),
        (199, 199, 399)
    );

    let limited = run(
        &input,
        Config {
            max_depth: 3,
            ..config(peel)
        },
    );
    assert_eq!(
        (limited.depth, limited.splits, limited.leaf_sorts),
        (3, 3, 1)
    );
}

#[test]
fn linear_grid_respects_the_integer_depth_bound() {
    fn check<const BINS: u128>(input: &[u64]) {
        let bound = (0..).find(|&d| BINS.pow(d) >= 1 << 64).unwrap() as usize;
        assert!(run(input, config(linear::<BINS>)).depth <= bound);
    }
    let mut powers: Vec<u64> = (0..64).map(|shift| 1 << shift).collect();
    powers.extend(0..4);
    powers.extend([u64::MAX - 1, u64::MAX]);
    let near_maximum: Vec<u64> = powers.iter().map(|key| u64::MAX - key).collect();
    for input in [powers, near_maximum] {
        check::<2>(&input);
        check::<3>(&input);
        check::<16>(&input);
        check::<256>(&input);
    }
}

#[test]
fn missing_progress_uses_one_leaf_sort() {
    let leaf = Stats {
        nodes: 1,
        leaf_sorts: 1,
        ..Stats::default()
    };
    assert_eq!(run(&[9, 1, 5], config(no_candidate)), leaf);
    assert_eq!(run(&[9, 1, 5], config(rounded_outside)), leaf);
    // Consecutive values have no key strictly between them.
    assert_eq!(run(&[8, 7, 8, 7], config(linear::<16>)), leaf);
}

#[test]
fn constant_blocks_stop_without_sorting() {
    assert_eq!(run(&[7; 100_000], config(linear::<4>)).leaf_sorts, 0);

    let mut outlier = vec![7; 99_999];
    outlier.push(1_000);
    let stats = run(&outlier, config(linear::<4>));
    assert_eq!((stats.splits, stats.nodes, stats.leaf_sorts), (1, 3, 0));
}

#[test]
fn unfavorable_or_undefined_estimates_use_the_leaf_sort() {
    for (savings, cost) in [(1.0, 1.0), (0.0, 1.0), (f64::NAN, 0.0), (1.0, f64::NAN)] {
        let stats = run(
            &[9, 1, 5],
            Config {
                savings,
                cost,
                ..config(linear::<4>)
            },
        );
        assert_eq!((stats.splits, stats.leaf_sorts), (0, 1));
    }
}
