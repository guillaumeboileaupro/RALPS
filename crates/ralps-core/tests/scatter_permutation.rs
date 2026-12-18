//! Checks that the scatter is a bitwise permutation of its input (R06, Lemma 3 of METHOD.md).
//!
//! The scatter is generic, so it can move the index of each key instead of the key. With the same bin
//! function and offsets, the moved indices give the permutation that the scatter applies. A list of
//! `n` indices that holds each of `0..n` once shows that each output position is written exactly once.

use ralps_core::{
    reference_sort, scatter, BlockGrid, Bounds, Histogram, SortKey, SortParameters, WorkerOffsets,
};

/// SplitMix64, so that the test needs no dependency, which `ralps-core` must not have.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^ (value >> 31)
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }
}

fn bits<K: SortKey>(keys: &[K]) -> Vec<K::Bits> {
    keys.iter().map(|key| key.key_bits()).collect()
}

/// Scatter one block cut into chunks of the given lengths, and check that the scatter applies a
/// permutation that keeps the bits of every key.
fn check_permutation<K: SortKey>(keys: &[K], lengths: &[usize], grid_intervals: usize) {
    let parameters = SortParameters {
        grid_intervals,
        ..SortParameters::default()
    };
    let grid = BlockGrid::union(&Bounds::of(keys), &parameters.validate().unwrap());
    let mut starts = vec![0];
    for &length in lengths {
        starts.push(starts.last().unwrap() + length);
    }
    assert_eq!(starts.last(), Some(&keys.len()));
    let chunk = |worker: usize| starts[worker]..starts[worker + 1];
    let chunks: Vec<&[K]> = (0..lengths.len()).map(|t| &keys[chunk(t)]).collect();
    let rows: Vec<Histogram> = chunks
        .iter()
        .map(|keys| Histogram::count(&grid, keys).unwrap())
        .collect();
    let offsets = WorkerOffsets::new(grid.cell_count(), &rows, lengths).unwrap();
    let count = keys.len();

    // Move the indices. Three extra positions must stay unwritten.
    let indices: Vec<usize> = (0..count).collect();
    let index_chunks: Vec<&[usize]> = (0..lengths.len()).map(|t| &indices[chunk(t)]).collect();
    let mut moved = vec![usize::MAX; count + 3];
    let cell_of_index = |index: usize| grid.cell_of(keys[index]);
    scatter(&index_chunks, &offsets, cell_of_index, &mut moved).unwrap();
    assert_eq!(moved[count..], [usize::MAX; 3]);

    // Each index appears once, so positions and input keys are in bijection: no position is written
    // twice or left unwritten, and no key is lost or duplicated.
    let mut seen = vec![false; count];
    for (position, &index) in moved[..count].iter().enumerate() {
        assert!(index < count, "position {position} was not written");
        assert!(!seen[index], "index {index} was written twice");
        seen[index] = true;
    }

    // Each range of worker t and cell j holds the indices of chunk t in cell j, in chunk order.
    let cells: Vec<usize> = keys.iter().map(|&key| grid.cell_of(key).unwrap()).collect();
    for worker in 0..lengths.len() {
        let mut expected = vec![Vec::new(); grid.cell_count()];
        for index in chunk(worker) {
            expected[cells[index]].push(index);
        }
        for (cell, expected) in expected.iter().enumerate() {
            let range = offsets.range(worker, cell).unwrap();
            assert_eq!(moved[range], *expected, "worker {worker} cell {cell}");
        }
    }

    // Moving the keys applies the same permutation and keeps every bit, NaN payloads included.
    let mut placed: Vec<K> = keys.iter().rev().copied().collect();
    placed.extend(keys.first().into_iter().cycle().take(3));
    let tail = bits(&placed[count..]);
    scatter(&chunks, &offsets, |key| grid.cell_of(key), &mut placed).unwrap();
    let permuted: Vec<K> = moved[..count].iter().map(|&index| keys[index]).collect();
    assert_eq!(bits(&placed[..count]), bits(&permuted));
    assert_eq!(bits(&placed[count..]), tail);

    // Lemma 4: sorting each cell gives the reference sort.
    for cell in 0..grid.cell_count() {
        reference_sort(&mut placed[offsets.bins().range(cell).unwrap()]);
    }
    let mut sorted = keys.to_vec();
    reference_sort(&mut sorted);
    assert_eq!(bits(&placed[..count]), bits(&sorted));
}

/// Random chunk lengths that sum to `count`, with empty chunks.
fn random_lengths(random: &mut Random, count: usize) -> Vec<usize> {
    let workers = 1 + random.below(9);
    let mut cuts: Vec<usize> = (1..workers).map(|_| random.below(count + 1)).collect();
    cuts.push(0);
    cuts.push(count);
    cuts.sort_unstable();
    cuts.windows(2).map(|pair| pair[1] - pair[0]).collect()
}

/// Scatter random blocks whose keys come from `key`, with random sizes, chunks and grids.
fn check_random<K: SortKey>(seed: u64, key: impl Fn(&mut Random) -> K) {
    let mut random = Random(seed);
    for _ in 0..300 {
        let count = random.below(400);
        let keys: Vec<K> = (0..count).map(|_| key(&mut random)).collect();
        let lengths = random_lengths(&mut random, count);
        let grid_intervals = [2, 3, 8, 64, 1_000][random.below(5)];
        check_permutation(&keys, &lengths, grid_intervals);
    }
}

/// Draw a special value, one of the first two special values so that keys repeat, or a key made from
/// random bits.
fn pick<K: Copy>(random: &mut Random, special: &[K], raw: impl FnOnce(u64) -> K) -> K {
    match random.below(4) {
        0 => special[random.below(special.len())],
        1 => special[random.below(2)],
        _ => raw(random.next()),
    }
}

#[test]
fn integer_scatters_are_permutations() {
    check_random(1, |r| pick(r, &[0, u32::MAX, 1, 7], |bits| bits as u32));
    check_random(2, |r| pick(r, &[0, u64::MAX, 1, 1 << 63], |bits| bits));
    check_random(3, |r| {
        pick(r, &[i32::MIN, i32::MAX, -1, 0, 1], |bits| bits as i32)
    });
    check_random(4, |r| {
        pick(r, &[i64::MIN, i64::MAX, -1, 0, 1], |bits| bits as i64)
    });
}

#[test]
fn float_scatters_keep_every_bit() {
    let f32_special = [
        f32::from_bits(0x7fc0_0001),
        -0.0,
        0.0,
        f32::from_bits(0xffc0_0003),
        f32::from_bits(0x7f80_0001),
        f32::from_bits(0xff80_0001),
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::from_bits(1),
        f32::from_bits(0x8000_0001),
        f32::MIN_POSITIVE,
        f32::MAX,
        f32::MIN,
        1.0,
    ];
    let f64_special = [
        f64::from_bits(0x7ff8_0000_0000_0001),
        -0.0,
        0.0,
        f64::from_bits(0xfff8_0000_0000_0003),
        f64::from_bits(0x7ff0_0000_0000_0001),
        f64::from_bits(0xfff0_0000_0000_0001),
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(1),
        f64::from_bits(0x8000_0000_0000_0001),
        f64::MIN_POSITIVE,
        f64::MAX,
        f64::MIN,
        1.0,
    ];
    check_random(5, |r| {
        pick(r, &f32_special, |bits| f32::from_bits(bits as u32))
    });
    check_random(6, |r| pick(r, &f64_special, f64::from_bits));
    // Keys that differ only in their NaN payload or zero sign must not be exchanged.
    let nan = |payload: u32| f32::from_bits(0x7fc0_0000 | payload);
    let keys = [
        nan(5),
        -0.0,
        nan(1),
        0.0,
        nan(3),
        -0.0,
        -nan(2),
        0.0,
        nan(1),
        -nan(9),
    ];
    for lengths in [vec![10], vec![3, 0, 7], vec![1; 10]] {
        for grid_intervals in [2, 64] {
            check_permutation(&keys, &lengths, grid_intervals);
        }
    }
}

#[test]
fn tiny_and_constant_blocks_are_permutations() {
    check_permutation::<u64>(&[], &[], 2);
    check_permutation::<u64>(&[], &[0, 0], 2);
    check_permutation(&[9_i32], &[0, 1, 0], 8);
    check_permutation(&[f64::NAN; 5], &[2, 3], 8);
    check_permutation(&[7_u32; 50], &[25, 0, 25], 1_000);
}
