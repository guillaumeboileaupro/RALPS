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
}

impl SampleStats {
    fn leaf() -> Self {
        Self {
            splits: 0,
            leaves: 1,
        }
    }

    fn add(self, other: Self) -> Self {
        Self {
            splits: self.splits + other.splits,
            leaves: self.leaves + other.leaves,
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
/// a splitter. The 255 splitters form an implicit tree, and a key reaches its bucket in 8 comparisons
/// without a branch that depends on it. Bucket `b` holds the keys above splitter `b - 1` and at most
/// splitter `b`. Each chunk keeps the bucket of each key in one byte and counts its keys per bucket in a
/// private histogram. The scratch array is then cut into one exclusive slice per chunk and bucket, as in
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
        let buckets: Vec<_> = buckets.filter(|(bucket, _)| !bucket.is_empty()).collect();
        let stats = buckets
            .into_par_iter()
            .with_max_len(1)
            .map(|(bucket, home)| {
                let stats = if bucket.len() > share && bucket.len() > SAMPLE_MIN_KEYS {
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
            leaves: 0,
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

/// The 255 splitters of a split in an implicit tree: node `i` has the children `2 i` and `2 i + 1`, and node
/// 0 is not used.
struct SplitterTree<K> {
    nodes: Vec<K>,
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
        let mut nodes = vec![first; SAMPLE_BUCKETS];
        fill(&mut nodes, &splitters, 1);
        Some(Self { nodes })
    }

    /// Bucket of a key: the number of splitters below it.
    fn bucket(&self, key: K) -> usize {
        let mut node = 1;
        for _ in 0..SAMPLE_LEVELS {
            node = 2 * node + usize::from(key.total_order(&self.nodes[node]).is_gt());
        }
        node - SAMPLE_BUCKETS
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

    #[test]
    fn equal_splitters_give_no_tree() {
        assert!(SplitterTree::sample(&[7_u64; 1 << 13]).is_none());
        assert!(SplitterTree::sample(&[1_u64; 100]).is_none());
    }
}
