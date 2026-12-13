//! Executable checks for R04, R05 and Lemmas 1 and 2 of METHOD.md.
//! The functions below are test references, not the production histogram.

use std::cmp::Ordering;

type Compare<T> = fn(&T, &T) -> Ordering;

fn boundaries<T: Copy>(low: T, high: T, candidates: &[T], compare: Compare<T>) -> Vec<T> {
    let mut result: Vec<T> = candidates
        .iter()
        .copied()
        .filter(|key| compare(&low, key).is_lt() && compare(key, &high).is_lt())
        .collect();
    result.extend([low, high]);
    result.sort_unstable_by(compare);
    result.dedup_by(|left, right| compare(left, right).is_eq());
    result
}

fn locate<T>(edges: &[T], key: &T, compare: Compare<T>) -> Option<usize> {
    let rank = edges.partition_point(|edge| compare(edge, key).is_le());
    let last_edge = edges.last()?;
    if rank == 0 || compare(key, last_edge).is_gt() {
        return None;
    }
    Some((rank - 1).min(edges.len() - 2))
}

/// Independent oracle: evaluate every interval definition without using a rank.
fn containing_cells<T>(edges: &[T], key: &T, compare: Compare<T>) -> Vec<usize> {
    let cell_count = edges.len() - 1;
    (0..cell_count)
        .filter(|&cell| {
            let upper = compare(key, &edges[cell + 1]);
            let below_upper = upper.is_lt() || (cell + 1 == cell_count && upper.is_eq());
            compare(&edges[cell], key).is_le() && below_upper
        })
        .collect()
}

fn histogram<T>(edges: &[T], keys: &[T], compare: Compare<T>) -> Vec<usize> {
    let mut counts = vec![0; edges.len() - 1];
    for key in keys {
        let cell = locate(edges, key, compare).expect("key must be inside the bounds");
        assert_eq!(containing_cells(edges, key, compare), [cell]);
        counts[cell] += 1;
    }
    assert_eq!(counts.iter().sum::<usize>(), keys.len());
    counts
}

/// Lemma 2b: sum the union cells contained in each parent cell.
fn marginal_from_union(parent: &[u64], union: &[u64], counts: &[usize]) -> Vec<usize> {
    let mut result = vec![0; parent.len() - 1];
    for (edge, count) in union.iter().zip(counts) {
        result[locate(parent, edge, u64::cmp).unwrap()] += count;
    }
    result
}

/// Lemma 2c: recover union counts from the two cumulative marginals.
fn union_from_marginals(grids: [(&[u64], &[usize]); 2], union: &[u64]) -> Vec<usize> {
    let cumulative: Vec<usize> = union
        .iter()
        .map(|edge| {
            let (position, counts) = grids
                .iter()
                .find_map(|(edges, counts)| Some((edges.binary_search(edge).ok()?, counts)))
                .expect("every union boundary belongs to a grid");
            counts[..position].iter().sum()
        })
        .collect();
    cumulative
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .collect()
}

fn check_grids(low: u64, high: u64, linear: &[u64], geometric: &[u64], keys: &[u64]) -> Vec<usize> {
    let linear_edges = boundaries(low, high, linear, u64::cmp);
    let geometric_edges = boundaries(low, high, geometric, u64::cmp);
    let union_edges = boundaries(low, high, &[linear, geometric].concat(), u64::cmp);
    assert!(union_edges.len() <= linear_edges.len() + geometric_edges.len() - 2);

    let union_counts = histogram(&union_edges, keys, u64::cmp);
    let linear_counts = histogram(&linear_edges, keys, u64::cmp);
    let geometric_counts = histogram(&geometric_edges, keys, u64::cmp);
    assert_eq!(
        marginal_from_union(&linear_edges, &union_edges, &union_counts),
        linear_counts
    );
    assert_eq!(
        marginal_from_union(&geometric_edges, &union_edges, &union_counts),
        geometric_counts
    );
    let grids = [
        (linear_edges.as_slice(), linear_counts.as_slice()),
        (geometric_edges.as_slice(), geometric_counts.as_slice()),
    ];
    assert_eq!(union_from_marginals(grids, &union_edges), union_counts);
    union_counts
}

#[test]
fn worked_example_matches_documented_counts() {
    let keys = [900, 2, 40, 120, 700, 5, 80, 330, 500, 999, 10, 100];
    let counts = check_grids(1, 1000, &[334, 667], &[10, 100], &keys);
    assert_eq!(counts, [2, 3, 3, 1, 3]);
}

#[test]
fn every_small_grid_pair_has_exact_membership() {
    const HIGH: u64 = 6;
    // Key k occurs k + 1 times, so moving a key to another cell changes the counts.
    let keys: Vec<u64> = (0..=HIGH)
        .flat_map(|key| std::iter::repeat_n(key, key as usize + 1))
        .collect();
    let subset = |mask: u64| -> Vec<u64> { (0..=HIGH).filter(|k| mask >> k & 1 == 1).collect() };
    for linear_mask in 0..1 << (HIGH + 1) {
        for geometric_mask in 0..1 << (HIGH + 1) {
            check_grids(
                0,
                HIGH,
                &subset(linear_mask),
                &subset(geometric_mask),
                &keys,
            );
        }
    }
}

#[test]
fn rounded_candidates_are_clipped_and_deduplicated() {
    let edges = boundaries(10, 20, &[9, 10, 15, 15, 12, 20, 21, u64::MAX], u64::cmp);
    assert_eq!(edges, [10, 12, 15, 20]);
    assert_eq!(boundaries(10, 11, &[10, 10, 11], u64::cmp), [10, 11]);
}

#[test]
fn keys_outside_the_bounds_are_rejected() {
    let edges = boundaries(10, 20, &[15], u64::cmp);
    assert_eq!(locate(&edges, &9, u64::cmp), None);
    assert_eq!(locate(&edges, &21, u64::cmp), None);
    assert_eq!(locate(&edges, &20, u64::cmp), Some(1));
}

#[test]
fn signed_extrema_have_exact_membership() {
    let keys = [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];
    let edges = boundaries(i64::MIN, i64::MAX, &[-1, 0, 1], i64::cmp);
    assert_eq!(histogram(&edges, &keys, i64::cmp), [2, 1, 1, 3]);
}

#[test]
fn float_boundaries_follow_total_order() {
    let candidates = [0.0, f64::NAN, -0.0, 0.0, -f64::NAN, f64::INFINITY, 1.0];
    let edges = boundaries(-f64::MAX, f64::MAX, &candidates, f64::total_cmp);
    let bits = |values: &[f64]| -> Vec<u64> { values.iter().map(|v| v.to_bits()).collect() };
    assert_eq!(bits(&edges), bits(&[-f64::MAX, -0.0, 0.0, 1.0, f64::MAX]));

    let subnormal = f64::from_bits(1);
    let keys = [-f64::MAX, -subnormal, -0.0, 0.0, subnormal, 1.0, f64::MAX];
    assert_eq!(histogram(&edges, &keys, f64::total_cmp), [2, 1, 2, 2]);
    assert_eq!(locate(&edges, &f64::NAN, f64::total_cmp), None);
    assert_eq!(locate(&edges, &-f64::NAN, f64::total_cmp), None);
}
