use std::ops::Range;

use crate::ContractViolation;

/// One of the two buffers that hold the keys of a block (METHOD.md, Section 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Buffer {
    /// The array to sort. It holds the root and must hold every key at the end.
    Primary,
    /// The scratch array. It has the same length as the primary array.
    Scratch,
}

impl Buffer {
    /// The buffer that a scatter from this buffer writes to.
    pub fn other(self) -> Self {
        match self {
            Self::Primary => Self::Scratch,
            Self::Scratch => Self::Primary,
        }
    }

    /// The buffer that holds the keys of a node at `depth`. The root is in the primary buffer, and each
    /// scatter moves the keys of a node to the other buffer, at the same positions.
    pub fn at_depth(depth: usize) -> Self {
        if depth.is_multiple_of(2) {
            Self::Primary
        } else {
            Self::Scratch
        }
    }
}

/// Positions of a sorted leaf and the buffer that holds its keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leaf {
    pub range: Range<usize>,
    pub buffer: Buffer,
}

/// Allocate a scratch array of `len` copies of `fill`, or return `None` when the memory is not
/// available. The caller can then sort without scratch, because the leaf sort needs none (R14).
pub fn allocate_scratch<K: Copy>(len: usize, fill: K) -> Option<Vec<K>> {
    let mut keys = Vec::new();
    keys.try_reserve_exact(len).ok()?;
    keys.resize(len, fill);
    Some(keys)
}

/// The primary and scratch arrays of one block, with exclusive access to both.
///
/// A node owns the same positions in both arrays. Its scatter reads them in one array and writes them
/// in the other, so the borrows of the two arrays never overlap.
#[derive(Debug)]
pub struct Buffers<'a, K> {
    primary: &'a mut [K],
    scratch: &'a mut [K],
}

impl<'a, K: Copy> Buffers<'a, K> {
    /// Pair the array to sort with a scratch array. A scratch array of another length returns
    /// [`ContractViolation::OutputTooSmall`] when it is shorter and
    /// [`ContractViolation::CountMismatch`] when it is longer.
    pub fn new(primary: &'a mut [K], scratch: &'a mut [K]) -> Result<Self, ContractViolation> {
        if scratch.len() < primary.len() {
            return Err(ContractViolation::OutputTooSmall);
        }
        if scratch.len() > primary.len() {
            return Err(ContractViolation::CountMismatch);
        }
        Ok(Self { primary, scratch })
    }

    /// Number of keys of the block.
    pub fn len(&self) -> usize {
        self.primary.len()
    }

    pub fn is_empty(&self) -> bool {
        self.primary.is_empty()
    }

    /// Cut both arrays at the same position, so that two threads can each own a part. `None` when the
    /// block has fewer than `keys` keys.
    pub fn split_at(self, keys: usize) -> Option<(Self, Self)> {
        if keys > self.len() {
            return None;
        }
        let (primary, primary_rest) = self.primary.split_at_mut(keys);
        let (scratch, scratch_rest) = self.scratch.split_at_mut(keys);
        let first = Self { primary, scratch };
        let second = Self {
            primary: primary_rest,
            scratch: scratch_rest,
        };
        Some((first, second))
    }

    /// Keys of one range in one buffer, for example to sort a leaf. `None` when the range is not
    /// inside the block.
    pub fn keys_mut(&mut self, buffer: Buffer, range: Range<usize>) -> Option<&mut [K]> {
        match buffer {
            Buffer::Primary => self.primary.get_mut(range),
            Buffer::Scratch => self.scratch.get_mut(range),
        }
    }

    /// The keys of one range in `source`, and the same range in the other buffer, which a scatter
    /// writes. `None` when the range is not inside the block.
    pub fn scatter_pair(
        &mut self,
        source: Buffer,
        range: Range<usize>,
    ) -> Option<(&[K], &mut [K])> {
        let primary = self.primary.get_mut(range.clone())?;
        let scratch = self.scratch.get_mut(range)?;
        Some(match source {
            Buffer::Primary => (primary, scratch),
            Buffer::Scratch => (scratch, primary),
        })
    }

    /// Make sure that the keys of a finished leaf, held by `buffer`, are in the primary array. Return the
    /// number of copied keys, which is 0 for a leaf in the primary array, or `None` when the range is not
    /// inside the block.
    ///
    /// A leaf owns the same positions in both arrays, so the copy overwrites no other node.
    pub fn publish(&mut self, buffer: Buffer, range: Range<usize>) -> Option<usize> {
        let (keys, target) = self.scatter_pair(buffer, range)?;
        match buffer {
            Buffer::Primary => Some(0),
            Buffer::Scratch => {
                target.copy_from_slice(keys);
                Some(keys.len())
            }
        }
    }

    /// Copy every leaf held by the scratch array to the same positions of the primary array, and return
    /// the number of copied keys. This is R in Lemma 8: each key is copied at most once.
    ///
    /// The leaves must be in ascending position order and cover the block exactly once. Empty leaves are
    /// allowed. Otherwise the result is [`ContractViolation::InvalidLeaves`] and nothing is copied.
    pub fn reconcile(self, leaves: &[Leaf]) -> Result<usize, ContractViolation> {
        let mut covered = 0;
        for leaf in leaves {
            if leaf.range.start != covered || leaf.range.end < leaf.range.start {
                return Err(ContractViolation::InvalidLeaves);
            }
            covered = leaf.range.end;
        }
        if covered != self.len() {
            return Err(ContractViolation::InvalidLeaves);
        }
        let mut copied = 0;
        for leaf in leaves.iter().filter(|leaf| leaf.buffer == Buffer::Scratch) {
            let range = leaf.range.clone();
            copied += range.len();
            self.primary[range.clone()].copy_from_slice(&self.scratch[range]);
        }
        Ok(copied)
    }
}
