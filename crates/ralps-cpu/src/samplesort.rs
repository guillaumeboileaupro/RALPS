use std::mem::size_of;

use ralps_core::{
    allocate_scratch, presorted_leaf_by, reference_sort, sort_single_leaf, standard_leaf,
    BlockSettings, ContractViolation, SortKey, WorkerOffsets,
};
use rayon::prelude::*;

use crate::scatter::cut_output;
use crate::{key_order_chunks, CpuPool};

/// Number of buckets of one split of [`samplesort`]: 255 splitters in a tree of 8 levels.
pub const SAMPLE_BUCKETS: usize = 1 << SAMPLE_LEVELS;

const SAMPLE_LEVELS: u32 = 8;

/// Sample keys per bucket.
const OVERSAMPLING: usize = 16;

/// Largest block that [`samplesort`] sorts with [`reference_sort`] instead of splitting it. It is also the
/// smallest chunk of a split.
pub const SAMPLE_MIN_KEYS: usize = 1 << 15;

/// Totals of one [`samplesort`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SampleStats {
    /// Number of blocks that were split into buckets.
    pub splits: usize,
    /// Number of blocks sorted by [`reference_sort`], reversed or left in place, buckets included.
    pub leaves: usize,
    /// Number of nonempty equality buckets: leaves whose keys all equal one splitter, left in place (P15.1).
    pub equal_buckets: usize,
}

impl SampleStats {
    fn leaf() -> Self {
        Self {
            leaves: 1,
            ..Self::default()
        }
    }

    fn equal_bucket() -> Self {
        Self {
            leaves: 1,
            equal_buckets: 1,
            ..Self::default()
        }
    }

    fn add(self, other: Self) -> Self {
        Self {
            splits: self.splits + other.splits,
            leaves: self.leaves + other.leaves,
            equal_buckets: self.equal_buckets + other.equal_buckets,
        }
    }
}

/// Sort `keys` by a parallel samplesort on the workers of `pool` (P14.1).
///
/// The output is the output of [`reference_sort`], bit for bit, for every number of workers. Keys that are
/// equal in the total order have the same bits, so the order of equal keys cannot be seen.
///
/// Of `settings`, only these are read:
/// - a block of at most `standard_max_keys` keys is sorted by [`reference_sort`] (P13.2);
/// - with `detect_presorted`, an ordered block is one leaf, as in [`crate::sort_block`] (P13.1);
/// - `config.max_depth()` bounds the depth of the splits;
/// - `budget` must admit the scratch array of one copy of the keys, and `config.chunk_keys()` sets the
///   chunks of the presortedness check. The bucket bytes of a split, one byte per key, are not counted.
///
/// A split takes `OVERSAMPLING` keys per bucket at a regular stride, sorts them and keeps every 16th one as
/// a splitter. The distinct splitters, padded with the largest one to 255, form an implicit tree, and a key
/// reaches its bucket in 8 comparisons without a branch that depends on it. A key above distinct splitter
/// `j - 1` and at most distinct splitter `j` goes to the bucket of `j`, and a key above all of them to the last
/// bucket. A splitter that occurs at least twice among the 255 is frequent in the block: the keys equal to it
/// get an equality bucket of their own, right after the bucket of `j`, and that bucket is neither sorted nor
/// split again (P15.1). Each chunk keeps the bucket of each key in one byte and counts its keys per bucket in
/// a private histogram. The scratch array is then cut into one exclusive slice per chunk and bucket, as in
/// [`crate::scatter_chunks`], and each chunk copies its keys into its own slices. Each bucket is then sorted by
/// [`reference_sort`], or split again when it holds more than 4 times its share and more than
/// `SAMPLE_MIN_KEYS` keys, and copied back.
///
/// A block is sorted by [`reference_sort`] without a split when it has at most `SAMPLE_MIN_KEYS` keys, at
/// the depth bound, when its splitters are all equal, or when the scratch array is refused. Every split
/// therefore has at least two nonempty buckets, and the recursion ends. A [`ContractViolation`] is a
/// defect in RALPS, and the contents of `keys` are then not specified.
pub fn samplesort<K: SortKey>(
    pool: &CpuPool,
    keys: &mut [K],
    settings: &BlockSettings,
) -> Result<SampleStats, ContractViolation> {
    if let Some(reason) = standard_leaf(keys, settings) {
        sort_single_leaf(keys, reason);
        return Ok(SampleStats::leaf());
    }
    pool.run(|| {
        let chunk_keys = settings.config.chunk_keys();
        if let Some(reason) =
            presorted_leaf_by(keys, settings, |keys| key_order_chunks(keys, chunk_keys))
        {
            sort_single_leaf(keys, reason);
            return Ok(SampleStats::leaf());
        }
        let bytes = keys.len().saturating_mul(size_of::<K>());
        let scratch = match keys.first() {
            Some(&first) if keys.len() > SAMPLE_MIN_KEYS && settings.budget.admits(bytes) => {
                allocate_scratch(keys.len(), first)
            }
            _ => None,
        };
        let Some(mut scratch) = scratch else {
            reference_sort(keys);
            return Ok(SampleStats::leaf());
        };
        let split = Split {
            pool,
            chunks: pool.workers().get() * 4,
        };
        split.sort(keys, &mut scratch, settings.config.max_depth())
    })
}

/// The splits of one [`samplesort`].
struct Split<'a> {
    pool: &'a CpuPool,
    /// Number of chunks of a block of many keys.
    chunks: usize,
}

impl Split<'_> {
    /// Sort `keys`, with `scratch` of the same length.
    fn sort<K: SortKey>(
        &self,
        keys: &mut [K],
        scratch: &mut [K],
        depth: usize,
    ) -> Result<SampleStats, ContractViolation> {
        let tree = (keys.len() > SAMPLE_MIN_KEYS && depth > 0)
            .then(|| SplitterTree::sample(keys))
            .flatten();
        let Some(tree) = tree else {
            reference_sort(keys);
            return Ok(SampleStats::leaf());
        };
        let positions = self.scatter(&tree, keys, scratch)?;
        let share = 4 * keys.len() / SAMPLE_BUCKETS;
        let buckets = cut(scratch, &positions)
            .into_iter()
            .zip(cut(keys, &positions));
        let buckets: Vec<_> = buckets
            .enumerate()
            .filter(|(_, (bucket, _))| !bucket.is_empty())
            .collect();
        let stats = buckets
            .into_par_iter()
            .with_max_len(1)
            .map(|(index, (bucket, home))| {
                let stats = if tree.is_equal[index] {
                    // Every key of the bucket equals its splitter, so it is in order.
                    SampleStats::equal_bucket()
                } else if bucket.len() > share && bucket.len() > SAMPLE_MIN_KEYS {
                    // The home of the bucket is free until the copy, so it is the scratch of the bucket.
                    self.sort(bucket, home, depth - 1)?
                } else {
                    reference_sort(bucket);
                    SampleStats::leaf()
                };
                home.copy_from_slice(bucket);
                Ok(stats)
            })
            .try_reduce(SampleStats::default, |a, b| Ok(a.add(b)))?;
        Ok(stats.add(SampleStats {
            splits: 1,
            ..SampleStats::default()
        }))
    }

    /// Copy the keys into the buckets of `tree` in `scratch`, and return the first position of each bucket,
    /// then the number of keys.
    fn scatter<K: SortKey>(
        &self,
        tree: &SplitterTree<K>,
        keys: &[K],
        scratch: &mut [K],
    ) -> Result<Vec<usize>, ContractViolation> {
        let chunk_keys = keys.len().div_ceil(self.chunks).max(SAMPLE_MIN_KEYS);
        let chunks: Vec<&[K]> = keys.chunks(chunk_keys).collect();
        let classified: Vec<(Vec<u8>, Vec<u64>)> = self.pool.run(|| {
            chunks
                .par_iter()
                .map(|chunk| tree.classify(chunk))
                .collect()
        });
        let rows: Vec<&[u64]> = classified.iter().map(|(_, row)| row.as_slice()).collect();
        let lengths: Vec<usize> = chunks.iter().map(|chunk| chunk.len()).collect();
        let offsets = WorkerOffsets::new(SAMPLE_BUCKETS, &rows, &lengths)?;
        let mut slices = cut_output(&offsets, scratch)?;
        self.pool.run(|| {
            slices
                .par_chunks_mut(SAMPLE_BUCKETS)
                .with_max_len(1)
                .zip(&chunks)
                .zip(&classified)
                .for_each(|((slices, chunk), (buckets, _))| place(chunk, buckets, slices));
        });
        Ok(offsets.bins().positions().to_vec())
    }
}

/// Copy the keys of one chunk to their buckets, in chunk order. The slices of the chunk hold exactly its
/// keys of each bucket, so every position is written once.
fn place<K: Copy>(chunk: &[K], buckets: &[u8], slices: &mut [&mut [K]]) {
    let mut cursors = [0_usize; SAMPLE_BUCKETS];
    for (&key, &bucket) in chunk.iter().zip(buckets) {
        let bucket = usize::from(bucket);
        slices[bucket][cursors[bucket]] = key;
        cursors[bucket] += 1;
    }
}

/// Cut `keys` at `positions`, which start at 0 and end at the length of `keys`.
fn cut<'a, K>(keys: &'a mut [K], positions: &[usize]) -> Vec<&'a mut [K]> {
    let mut slices = Vec::with_capacity(positions.len().saturating_sub(1));
    let mut rest = keys;
    for pair in positions.windows(2) {
        let (slice, others) = std::mem::take(&mut rest).split_at_mut(pair[1] - pair[0]);
        slices.push(slice);
        rest = others;
    }
    slices
}

/// The splitters of a split in an implicit tree: node `i` has the children `2 i` and `2 i + 1`, and node 0 is
/// not used. The tree gives the number of padded distinct splitters below a key; the tables turn it into the
/// output bucket of the key.
struct SplitterTree<K> {
    nodes: Vec<K>,
    /// Distinct splitter `j` at index `j`, then the largest splitter up to index 255.
    upper: Vec<K>,
    /// Output bucket of the keys of tree bucket `j` that are not equal to `upper[j]`.
    regular: [u8; SAMPLE_BUCKETS],
    /// Output bucket of the keys of tree bucket `j` that are equal to `upper[j]`: its equality bucket, or
    /// `regular[j]` when splitter `j` has none.
    equal: [u8; SAMPLE_BUCKETS],
    /// Whether an output bucket is an equality bucket.
    is_equal: [bool; SAMPLE_BUCKETS],
}

impl<K: SortKey> SplitterTree<K> {
    /// Splitters from a sample of `keys` at a regular stride, or `None` when they are all equal.
    fn sample(keys: &[K]) -> Option<Self> {
        let size = SAMPLE_BUCKETS * OVERSAMPLING;
        let stride = keys.len() / size;
        if stride == 0 {
            return None;
        }
        let mut sample: Vec<K> = (0..size).map(|index| keys[index * stride]).collect();
        reference_sort(&mut sample);
        let splitters: Vec<K> = (1..SAMPLE_BUCKETS)
            .map(|bucket| sample[bucket * OVERSAMPLING])
            .collect();
        let first = splitters[0];
        let last = splitters[splitters.len() - 1];
        if first.total_order(&last).is_eq() {
            return None;
        }
        // Distinct splitters, each with the number of times it occurs.
        let mut distinct: Vec<(K, usize)> = Vec::with_capacity(splitters.len());
        for &splitter in &splitters {
            match distinct.last_mut() {
                Some((previous, count)) if previous.total_order(&splitter).is_eq() => *count += 1,
                _ => distinct.push((splitter, 1)),
            }
        }
        let mut upper: Vec<K> = distinct.iter().map(|&(splitter, _)| splitter).collect();
        upper.resize(SAMPLE_BUCKETS, last);
        let mut nodes = vec![first; SAMPLE_BUCKETS];
        fill(&mut nodes, &upper[..SAMPLE_BUCKETS - 1], 1);
        // Output buckets in key order: the bucket of each distinct splitter, then its equality bucket when it
        // occurs twice or more, and the bucket above the largest splitter last. A splitter that occurs `c`
        // times takes `c` of the 255 places, so there are at most 256 output buckets.
        let mut regular = [0_u8; SAMPLE_BUCKETS];
        let mut equal = [0_u8; SAMPLE_BUCKETS];
        let mut is_equal = [false; SAMPLE_BUCKETS];
        let mut next = 0_usize;
        let mut output = |is_equal: &mut [bool; SAMPLE_BUCKETS], equality: bool| {
            is_equal[next] = equality;
            next += 1;
            // At most 256 output buckets, as above.
            (next - 1) as u8
        };
        for (index, &(_, count)) in distinct.iter().enumerate() {
            regular[index] = output(&mut is_equal, false);
            equal[index] = if count > 1 {
                output(&mut is_equal, true)
            } else {
                regular[index]
            };
        }
        let above = output(&mut is_equal, false);
        regular[distinct.len()..].fill(above);
        equal[distinct.len()..].fill(above);
        Some(Self {
            nodes,
            upper,
            regular,
            equal,
            is_equal,
        })
    }

    /// Output bucket of a key.
    fn bucket(&self, key: K) -> usize {
        let mut node = 1;
        for _ in 0..SAMPLE_LEVELS {
            node = 2 * node + usize::from(key.total_order(&self.nodes[node]).is_gt());
        }
        // The number of padded distinct splitters below the key.
        let below = node - SAMPLE_BUCKETS;
        let table = if key.total_order(&self.upper[below]).is_eq() {
            &self.equal
        } else {
            &self.regular
        };
        usize::from(table[below])
    }

    /// Bucket of each key of `chunk`, and the number of keys of `chunk` in each bucket.
    fn classify(&self, chunk: &[K]) -> (Vec<u8>, Vec<u64>) {
        let mut buckets = Vec::with_capacity(chunk.len());
        let mut counts = vec![0_u64; SAMPLE_BUCKETS];
        for &key in chunk {
            let bucket = self.bucket(key);
            counts[bucket] += 1;
            // There are 256 buckets.
            buckets.push(bucket as u8);
        }
        (buckets, counts)
    }
}

/// Put the sorted `splitters` in the subtree of `node`: its median at the node, the lower half to the left
/// and the upper half to the right.
fn fill<K: Copy>(nodes: &mut [K], splitters: &[K], node: usize) {
    if node >= nodes.len() || splitters.is_empty() {
        return;
    }
    let middle = splitters.len() / 2;
    nodes[node] = splitters[middle];
    fill(nodes, &splitters[..middle], 2 * node);
    fill(nodes, &splitters[middle + 1..], 2 * node + 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_goes_to_the_bucket_of_the_splitters_below_it() {
        let keys: Vec<u64> = (0..SAMPLE_BUCKETS as u64 * OVERSAMPLING as u64).collect();
        let tree = SplitterTree::sample(&keys).unwrap();
        // The splitters are 16, 32, ..., 4080.
        for key in keys {
            let below = (1..SAMPLE_BUCKETS as u64).filter(|&b| b * 16 < key).count();
            assert_eq!(tree.bucket(key), below, "key {key}");
        }
        assert_eq!(tree.bucket(u64::MAX), SAMPLE_BUCKETS - 1);
    }

    /// A sample of `SAMPLE_BUCKETS * OVERSAMPLING` keys where each value of `heavy` fills `width` places.
    fn sample_with(heavy: &[u64], width: usize) -> Vec<u64> {
        let size = SAMPLE_BUCKETS * OVERSAMPLING;
        let mut keys: Vec<u64> = (0..size as u64).map(|key| key * 10).collect();
        for (index, &value) in heavy.iter().enumerate() {
            let start = (index + 1) * size / (heavy.len() + 1);
            keys[start..start + width].fill(value);
        }
        keys.sort_unstable();
        keys
    }

    #[test]
    fn output_buckets_follow_the_key_order_and_only_frequent_splitters_have_an_equality_bucket() {
        // 3 values that take 100 places each, so about 6 splitters each, and values between them.
        let heavy = [10_005, 20_005, 30_005];
        let keys = sample_with(&heavy, 100);
        let tree = SplitterTree::sample(&keys).unwrap();
        let mut probes: Vec<u64> = keys
            .iter()
            .flat_map(|&key| [key.saturating_sub(1), key, key + 1])
            .collect();
        probes.extend([0, u64::MAX]);
        probes.sort_unstable();
        let buckets: Vec<usize> = probes.iter().map(|&key| tree.bucket(key)).collect();
        assert!(
            buckets.windows(2).all(|pair| pair[0] <= pair[1]),
            "bucket order"
        );
        for (&key, &bucket) in probes.iter().zip(&buckets) {
            assert_eq!(tree.is_equal[bucket], heavy.contains(&key), "key {key}");
        }
        // The keys just below and above a heavy value are in other buckets.
        for value in heavy {
            let bucket = tree.bucket(value);
            assert!(tree.bucket(value - 1) < bucket && bucket < tree.bucket(value + 1));
        }
        assert_eq!(
            tree.is_equal.iter().filter(|&&equal| equal).count(),
            heavy.len()
        );
    }

    #[test]
    fn splitters_that_all_repeat_give_at_most_256_output_buckets() {
        // The splitters are 0 once, then 1 to 127 twice each: 128 distinct splitters, 127 equality buckets and
        // the bucket above 127, which is the last of the 256.
        let size = SAMPLE_BUCKETS * OVERSAMPLING;
        let keys: Vec<u64> = (0..size as u64).map(|index| index / 32).collect();
        let tree = SplitterTree::sample(&keys).unwrap();
        assert_eq!(tree.bucket(u64::MAX), SAMPLE_BUCKETS - 1);
        assert_eq!(tree.is_equal.iter().filter(|&&equal| equal).count(), 127);
        // Each key from 0 to 128 has a bucket of its own, in order; 128 is above every splitter.
        let buckets: Vec<usize> = (0..=size as u64 / 32).map(|key| tree.bucket(key)).collect();
        assert!(
            buckets.windows(2).all(|pair| pair[0] < pair[1]),
            "{buckets:?}"
        );
    }

    #[test]
    fn distinct_splitters_keep_one_bucket_each() {
        let keys: Vec<u64> = (0..SAMPLE_BUCKETS as u64 * OVERSAMPLING as u64).collect();
        let tree = SplitterTree::sample(&keys).unwrap();
        assert!(!tree.is_equal.contains(&true));
        assert_eq!(tree.bucket(u64::MAX), SAMPLE_BUCKETS - 1);
    }

    #[test]
    fn equal_splitters_give_no_tree() {
        assert!(SplitterTree::sample(&[7_u64; 1 << 13]).is_none());
        assert!(SplitterTree::sample(&[1_u64; 100]).is_none());
    }
}
