//! Checks the quantile and radix fallback boundaries and their exact counts (METHOD.md, Section 5).

use std::num::NonZeroUsize;

use ralps_core::{
    choose_partition, quantile_candidates, radix_candidates, reference_sort, sample_keys, scatter,
    BlockGrid, Bounds, CostModel, Histogram, Partition, Region, SortKey, SortParameters,
    WorkerOffsets, MAX_DIGIT_BITS,
};

#[test]
fn samples_are_evenly_spaced() {
    let keys: Vec<u32> = (0..10).collect();
    assert_eq!(sample_keys(&keys, 3), [0, 3, 6]);
    assert_eq!(sample_keys(&keys, 5), [0, 2, 4, 6, 8]);
    assert_eq!(sample_keys(&keys, 0), [0_u32; 0]);
    assert_eq!(sample_keys(&keys, 10), keys);
    assert_eq!(sample_keys(&keys, 99), keys);
    assert_eq!(sample_keys::<u32>(&[], 4), [0_u32; 0]);
}

#[test]
fn quantile_candidates_take_evenly_spaced_ranks() {
    let mut sample: Vec<u32> = (1..=100).collect();
    sample.reverse();
    assert_eq!(quantile_candidates(&sample, 4), [26, 51, 76]);
    assert_eq!(quantile_candidates(&sample, 2), [51]);
    assert_eq!(quantile_candidates(&sample, 1), [0_u32; 0]);
    assert_eq!(quantile_candidates(&sample, 0), [0_u32; 0]);
    assert_eq!(quantile_candidates::<u32>(&[], 8), [0_u32; 0]);
    // More bins than keys repeat ranks, and the grid removes the repeats.
    assert_eq!(quantile_candidates(&[5_u32, 1, 3], 6), [1, 3, 3, 5, 5]);
    let floats = quantile_candidates(&[f64::NAN, -0.0, 0.0, -1.0], 4);
    let bits: Vec<u64> = floats.iter().map(|key| key.to_bits()).collect();
    assert_eq!(
        bits,
        [(-0.0_f64).to_bits(), 0.0_f64.to_bits(), f64::NAN.to_bits()]
    );
}

#[test]
fn radix_candidates_split_at_the_leading_digit() {
    let bounds = Bounds::of(&[0_u32, 255]);
    assert_eq!(radix_candidates(&bounds, 2), [64, 128, 192]);
    assert_eq!(radix_candidates(&bounds, 0), [128]);
    assert_eq!(
        radix_candidates(&bounds, 8),
        (1..=255).collect::<Vec<u32>>()
    );
    assert_eq!(
        radix_candidates(&bounds, 40),
        (1..=255).collect::<Vec<u32>>()
    );
    // The digit starts at the highest differing bit, so the bounds need not be aligned.
    assert_eq!(radix_candidates(&Bounds::of(&[100_u32, 103]), 1), [102]);
    assert_eq!(
        radix_candidates(&Bounds::of(&[1_000_u64, 1_000]), 4),
        [0_u64; 0]
    );
    assert_eq!(radix_candidates::<u64>(&Bounds::of(&[]), 4), [0_u64; 0]);
    // The sign bit comes first, so the first boundary of a signed range is zero.
    assert_eq!(radix_candidates(&Bounds::of(&[-128_i32, 127]), 2), [0]);
    assert_eq!(radix_candidates(&Bounds::of(&[i64::MIN, i64::MAX]), 1), [0]);
    // Lemma 11: two leading fraction bits split [1, 2) at 1.25, 1.5 and 1.75.
    assert_eq!(
        radix_candidates(&Bounds::of(&[1.0_f64, 1.99]), 2),
        [1.25, 1.5, 1.75]
    );
    assert_eq!(
        radix_candidates(&Bounds::of(&[1.0_f32, 1.99]), 2),
        [1.25, 1.5, 1.75]
    );
    let wide = radix_candidates(&Bounds::of(&[0_u64, u64::MAX]), MAX_DIGIT_BITS + 5);
    assert_eq!(wide.len(), (1 << MAX_DIGIT_BITS) - 1);
}

/// Count each cell with two searches of its boundaries in the sorted keys. This does not look for
/// the cell of a key.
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

/// Build the quantile and radix grids of `keys`, and compare their counts with the sorted keys.
fn check_exact_counts<K: SortKey>(keys: &[K]) {
    let bounds = Bounds::of(keys);
    let mut sorted = keys.to_vec();
    reference_sort(&mut sorted);
    let mut candidates = Vec::new();
    for size in [1, 16, 256] {
        for bins in [2, 7, 64] {
            candidates.push(quantile_candidates(&sample_keys(keys, size), bins));
        }
    }
    for digit_bits in [1, 3, 8, 12] {
        candidates.push(radix_candidates(&bounds, digit_bits));
    }
    for candidates in candidates {
        let grid = BlockGrid::from_candidates(&bounds, &candidates);
        let counts = Histogram::count(&grid, keys).unwrap();
        assert_eq!(counts.counts(), counts_from_sorted_keys(&grid, &sorted));
        assert_eq!(counts.total(), Ok(keys.len() as u64));
        // Every candidate strictly inside the bounds of its region is a boundary.
        for key in candidates {
            if let Some(range) = bounds.region(key.region()) {
                let inside =
                    range.min().total_order(&key).is_lt() && key.total_order(&range.max()).is_lt();
                let region = grid.region(key.region()).unwrap();
                let found = region
                    .interior()
                    .iter()
                    .any(|b| b.total_order(&key).is_eq());
                assert_eq!(found, inside, "{key:?}");
            }
        }
    }
}

#[test]
fn fallback_grids_count_every_key_exactly() {
    let random = |seed: u64| {
        let mut state = seed;
        move || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut value = state;
            value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            value ^ (value >> 31)
        }
    };
    let mut next = random(11);
    let raw: Vec<u64> = (0..3_000).map(|_| next()).collect();
    check_exact_counts(&raw);
    check_exact_counts(
        &raw.iter()
            .map(|&bits| bits as u32 % 1_000)
            .collect::<Vec<_>>(),
    );
    check_exact_counts(
        &raw.iter()
            .map(|&bits| (bits as i64) >> 40)
            .collect::<Vec<_>>(),
    );
    check_exact_counts(&raw.iter().map(|&bits| bits as i32).collect::<Vec<_>>());
    check_exact_counts(
        &raw.iter()
            .map(|&bits| f64::from_bits(bits))
            .collect::<Vec<_>>(),
    );
    let mut floats: Vec<f32> = raw
        .iter()
        .map(|&bits| f32::from_bits(bits as u32))
        .collect();
    floats.extend([
        -0.0,
        0.0,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::from_bits(1),
        -f32::NAN,
    ]);
    check_exact_counts(&floats);
    check_exact_counts(&[7_u64; 50]);
    check_exact_counts::<i32>(&[]);
}

#[test]
fn quantiles_balance_a_cluster_that_the_union_grid_cannot_split() {
    // 9,900 keys in [10^6, 10^6 + 10^4) and 100 outliers at both ends of the u64 range.
    let mut keys: Vec<u64> = (0..9_900_u64)
        .map(|i| 1_000_000 + i * 7_919 % 10_000)
        .collect();
    keys.extend((0..50).map(|i| i * 3));
    keys.extend((0..50).map(|i| u64::MAX - i * 5));
    keys.rotate_left(4_321);
    let bounds = Bounds::of(&keys);
    let parameters = SortParameters {
        grid_intervals: 16,
        ..SortParameters::default()
    };
    let grids = [
        BlockGrid::union(&bounds, &parameters.validate().unwrap()),
        BlockGrid::from_candidates(&bounds, &quantile_candidates(&sample_keys(&keys, 256), 16)),
        BlockGrid::from_candidates(&bounds, &radix_candidates(&bounds, 4)),
    ];
    let counts: Vec<Histogram> = grids
        .iter()
        .map(|grid| Histogram::count(grid, &keys).unwrap())
        .collect();
    let largest = |counts: &Histogram| counts.counts().iter().copied().max().unwrap();
    assert!(largest(&counts[0]) >= 9_900);
    assert!(largest(&counts[2]) >= 9_900);
    assert!(
        largest(&counts[1]) * 8 < keys.len() as u64,
        "{:?}",
        counts[1].counts()
    );
    let model = CostModel {
        workers: NonZeroUsize::new(8).unwrap(),
        ..CostModel::default()
    };
    let candidates: Vec<Partition> = counts
        .iter()
        .map(|counts| Partition::cells(counts.counts()))
        .collect();
    let (chosen, _) = choose_partition(&model, &candidates).unwrap();
    assert_eq!(chosen, 1);

    // Scatter with the chosen grid. Sorting each cell sorts the block.
    let grid = &grids[chosen];
    let chunks: Vec<&[u64]> = keys.chunks(1_000).collect();
    let rows: Vec<Histogram> = chunks
        .iter()
        .map(|chunk| Histogram::count(grid, chunk).unwrap())
        .collect();
    let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
    let offsets = WorkerOffsets::new(grid.cell_count(), &rows, &lengths).unwrap();
    let mut output = vec![0; keys.len()];
    scatter(&chunks, &offsets, |key| grid.cell_of(key), &mut output).unwrap();
    for cell in 0..grid.cell_count() {
        reference_sort(&mut output[offsets.bins().range(cell).unwrap()]);
    }
    let mut sorted = keys.clone();
    reference_sort(&mut sorted);
    assert_eq!(output, sorted);
}
