//! Executable checks for Lemmas 8 and 9 of METHOD.md.
//! The recursion below counts key accesses. It is not the production sort or a benchmark.

#[derive(Clone, Copy)]
struct Config {
    /// Intervals in the linear grid.
    bins: u64,
    /// Nodes with at most this many keys go directly to the leaf sort.
    small: usize,
    max_depth: usize,
    /// Reject every split at this depth after counting.
    reject_depth: usize,
}

const UNLIMITED: Config = Config {
    bins: 4,
    small: 1,
    max_depth: usize::MAX,
    reject_depth: usize::MAX,
};

/// Accesses are counted where they happen. Key totals are counted by node kind.
#[derive(Debug, Default)]
struct Costs {
    reads: usize,
    writes: usize,
    comparisons: usize,
    split_nodes: usize,
    split_keys: usize,
    rejected_keys: usize,
    bounds_only_keys: usize,
    copied_keys: usize,
    depth: usize,
}

impl Costs {
    fn read(&mut self, slot: &u64) -> u64 {
        self.reads += 1;
        *slot
    }

    fn write(&mut self, slot: &mut u64, key: u64) {
        self.writes += 1;
        *slot = key;
    }

    /// Return the number of edges that are less than or equal to the key.
    fn search(&mut self, edges: &[u64], key: u64) -> usize {
        let (mut low, mut high) = (0, edges.len());
        while low < high {
            let middle = low + (high - low) / 2;
            self.comparisons += 1;
            if edges[middle] <= key {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }
}

fn interior_edges(low: u64, high: u64, bins: u64) -> Vec<u64> {
    let width = u128::from(high - low);
    let offset = |i| u64::try_from(width * u128::from(i) / u128::from(bins)).unwrap();
    let mut edges: Vec<u64> = (1..bins).map(|i| low + offset(i)).collect();
    edges.retain(|&edge| low < edge && edge < high);
    edges.dedup();
    edges
}

/// Sort the leaf and copy it when it is in the scratch buffer. Leaf sort accesses are excluded.
fn finish(source: &mut [u64], other: &mut [u64], in_output: bool, costs: &mut Costs) {
    source.sort_unstable();
    if !in_output {
        costs.copied_keys += source.len();
        for (from, to) in source.iter().zip(other) {
            let key = costs.read(from);
            costs.write(to, key);
        }
    }
}

fn process(
    source: &mut [u64],
    other: &mut [u64],
    in_output: bool,
    depth: usize,
    config: Config,
    costs: &mut Costs,
) {
    costs.depth = costs.depth.max(depth);
    if source.len() <= config.small || depth >= config.max_depth {
        return finish(source, other, in_output, costs);
    }
    let (mut low, mut high) = (u64::MAX, u64::MIN);
    for slot in source.iter() {
        let key = costs.read(slot);
        (low, high) = (low.min(key), high.max(key));
    }
    let edges = interior_edges(low, high, config.bins);
    if edges.is_empty() {
        costs.bounds_only_keys += source.len();
        return finish(source, other, in_output, costs);
    }
    let mut counts = vec![0; edges.len() + 1];
    for slot in source.iter() {
        let key = costs.read(slot);
        counts[costs.search(&edges, key)] += 1;
    }
    if depth >= config.reject_depth {
        costs.rejected_keys += source.len();
        return finish(source, other, in_output, costs);
    }
    costs.split_nodes += 1;
    costs.split_keys += source.len();
    let mut cursors: Vec<usize> = (0..counts.len())
        .map(|bin| counts[..bin].iter().sum())
        .collect();
    for slot in source.iter() {
        let key = costs.read(slot);
        let cursor = &mut cursors[costs.search(&edges, key)];
        costs.write(&mut other[*cursor], key);
        *cursor += 1;
    }
    let (mut source, mut other) = (source, other);
    for count in counts.into_iter().filter(|&count| count > 0) {
        let (child, child_tail) = other.split_at_mut(count);
        let (child_other, source_tail) = source.split_at_mut(count);
        process(child, child_other, !in_output, depth + 1, config, costs);
        (other, source) = (child_tail, source_tail);
    }
}

/// Run the reference, check its output and verify the statements of Lemmas 8 and 9.
fn run(input: &[u64], config: Config) -> Costs {
    let mut output = input.to_vec();
    let mut scratch = vec![0; input.len()];
    let mut costs = Costs::default();
    process(&mut output, &mut scratch, true, 0, config, &mut costs);
    let mut expected = input.to_vec();
    expected.sort_unstable();
    assert_eq!(output, expected);

    let count = input.len();
    let profiled = 4 * costs.split_keys + 2 * costs.rejected_keys + costs.bounds_only_keys;
    assert_eq!(costs.reads + costs.writes, profiled + 2 * costs.copied_keys);
    assert!(costs.reads + costs.writes <= 4 * count * (costs.depth + 1));

    // A search over at most B - 1 interior edges uses at most ceil(log2(B)) comparisons.
    let searches = 2 * costs.split_keys + costs.rejected_keys;
    let per_search = config.bins.next_power_of_two().ilog2() as usize;
    assert!(costs.comparisons <= searches * per_search);

    // Every split node has more than `small` keys, so each depth has fewer than n / small of them.
    assert!(costs.split_nodes * (config.small + 1) <= count * costs.depth);
    costs
}

/// Deterministic keys with a wide range of magnitudes (SplitMix64 with a variable shift).
fn mixed_keys(count: u64) -> Vec<u64> {
    let key = |index: u64| {
        let mut z = index.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) >> (index % 64)
    };
    (1..=count).map(key).collect()
}

#[test]
fn counted_accesses_match_the_traffic_lemma() {
    let sorted: Vec<u64> = (0..3_000).collect();
    let inputs = [vec![], vec![5], vec![7; 500], sorted, mixed_keys(3_000)];
    for input in &inputs {
        for bins in [2, 3, 16, 100] {
            for small in [1, 100] {
                for max_depth in [0, 1, 2, 3, usize::MAX] {
                    for reject_depth in [0, 1, 2, usize::MAX] {
                        let config = Config {
                            bins,
                            small,
                            max_depth,
                            reject_depth,
                        };
                        run(input, config);
                    }
                }
            }
        }
    }
}

#[test]
fn traffic_bound_is_reached_at_an_odd_rejected_depth() {
    let input: Vec<u64> = (0..1_024).collect();
    let costs = run(
        &input,
        Config {
            reject_depth: 1,
            ..UNLIMITED
        },
    );
    assert_eq!((costs.depth, costs.copied_keys), (1, 1_024));
    assert_eq!(costs.reads + costs.writes, 4 * 1_024 * 2);

    // At an even depth the keys are already in the output buffer.
    let costs = run(
        &input,
        Config {
            reject_depth: 2,
            ..UNLIMITED
        },
    );
    assert_eq!((costs.depth, costs.copied_keys), (2, 0));
    assert_eq!(costs.reads + costs.writes, 4 * 1_024 * 3 - 2 * 1_024);
}

#[test]
fn leaf_only_paths_have_the_documented_cost() {
    let accesses = |input: &[u64], config| {
        let costs = run(input, config);
        (costs.reads, costs.writes)
    };
    let input = mixed_keys(1_000);
    assert_eq!(
        accesses(
            &input,
            Config {
                small: 1_000,
                ..UNLIMITED
            }
        ),
        (0, 0)
    );
    assert_eq!(
        accesses(
            &input,
            Config {
                max_depth: 0,
                ..UNLIMITED
            }
        ),
        (0, 0)
    );
    assert_eq!(
        accesses(
            &input,
            Config {
                reject_depth: 0,
                ..UNLIMITED
            }
        ),
        (2_000, 0)
    );
    assert_eq!(accesses(&[7; 1_000], UNLIMITED), (1_000, 0));
}

#[test]
fn a_small_threshold_limits_the_number_of_metadata_allocations() {
    let input = mixed_keys(20_000);
    let without_threshold = run(
        &input,
        Config {
            bins: 64,
            ..UNLIMITED
        },
    );
    let with_threshold = run(
        &input,
        Config {
            bins: 64,
            small: 64,
            ..UNLIMITED
        },
    );
    let cells = |costs: &Costs| costs.split_nodes * 64;
    assert!(cells(&with_threshold) <= input.len() * with_threshold.depth);
    assert!(with_threshold.split_nodes < without_threshold.split_nodes);
}
