//! Where the keys of a block are up to date: in main memory, on the device or both (P10.1).
//!
//! P09.7 found that the GPU sort converts, uploads and reads back every key for every pass. [`Residency`] records,
//! for each key of a block, whether its copy on the host and its copy on the device are current, so that a pass
//! transfers only the keys whose copy on its side is stale. It holds ranges, not one flag per key, and needs no GPU.

use std::fmt;
use std::ops::Range;

/// Disjoint, nonempty and non-adjacent ranges in ascending order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RangeSet {
    ranges: Vec<Range<usize>>,
}

impl RangeSet {
    pub fn ranges(&self) -> &[Range<usize>] {
        &self.ranges
    }

    /// Number of positions in the set.
    pub fn len(&self) -> usize {
        self.ranges.iter().map(Range::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// Add the positions of `range`, merging the ranges it overlaps or touches.
    pub fn insert(&mut self, range: Range<usize>) {
        if range.is_empty() {
            return;
        }
        let (mut start, mut end) = (range.start, range.end);
        // The ranges that overlap or touch `range` are consecutive.
        let first = self.ranges.partition_point(|kept| kept.end < start);
        let last = self.ranges.partition_point(|kept| kept.start <= end);
        if first < last {
            start = start.min(self.ranges[first].start);
            end = end.max(self.ranges[last - 1].end);
        }
        self.ranges.splice(first..last, std::iter::once(start..end));
    }

    /// Remove the positions of `range`.
    pub fn remove(&mut self, range: Range<usize>) {
        if range.is_empty() {
            return;
        }
        let first = self.ranges.partition_point(|kept| kept.end <= range.start);
        let last = self.ranges.partition_point(|kept| kept.start < range.end);
        let mut pieces = Vec::new();
        if first < last {
            let (low, high) = (&self.ranges[first], &self.ranges[last - 1]);
            if low.start < range.start {
                pieces.push(low.start..range.start);
            }
            if range.end < high.end {
                pieces.push(range.end..high.end);
            }
        }
        self.ranges.splice(first..last, pieces);
    }

    /// The parts of `range` that are not in the set, in ascending order.
    pub fn missing(&self, range: Range<usize>) -> Vec<Range<usize>> {
        let mut parts = Vec::new();
        let mut position = range.start;
        let first = self.ranges.partition_point(|kept| kept.end <= range.start);
        for kept in &self.ranges[first..] {
            if kept.start >= range.end {
                break;
            }
            if kept.start > position {
                parts.push(position..kept.start);
            }
            position = position.max(kept.end);
        }
        if position < range.end {
            parts.push(position..range.end);
        }
        parts
    }

    /// Whether every position of `range` is in the set. An empty range is.
    pub fn covers(&self, range: Range<usize>) -> bool {
        self.missing(range).is_empty()
    }
}

/// The side of a copy of the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Host,
    Device,
}

/// Why [`Residency`] refuses an operation. The residency is unchanged after an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResidencyError {
    /// The range is reversed or ends past the keys.
    OutOfBounds { range: Range<usize>, len: usize },
    /// A copy from `from` would read keys whose copy on that side is stale.
    Stale { from: Side, range: Range<usize> },
}

impl fmt::Display for ResidencyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfBounds { range, len } => {
                write!(f, "the range {range:?} is not inside {len} keys")
            }
            Self::Stale { from, range } => {
                write!(f, "the keys {range:?} are stale on the {from:?} side")
            }
        }
    }
}

impl std::error::Error for ResidencyError {}

/// Which copies of the keys of a block are current. Every key is current on at least one side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Residency {
    len: usize,
    host: RangeSet,
    device: RangeSet,
}

impl Residency {
    /// `len` keys that are current in main memory only, as before the first upload.
    pub fn on_host(len: usize) -> Self {
        let mut host = RangeSet::default();
        host.insert(0..len);
        Self {
            len,
            host,
            device: RangeSet::default(),
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The ranges whose copy on `side` is current.
    pub fn current(&self, side: Side) -> &RangeSet {
        match side {
            Side::Host => &self.host,
            Side::Device => &self.device,
        }
    }

    fn check(&self, range: &Range<usize>) -> Result<(), ResidencyError> {
        if range.start > range.end || range.end > self.len {
            return Err(ResidencyError::OutOfBounds {
                range: range.clone(),
                len: self.len,
            });
        }
        Ok(())
    }

    /// The parts of `range` to copy to `side` before reading them there.
    pub fn stale(
        &self,
        side: Side,
        range: Range<usize>,
    ) -> Result<Vec<Range<usize>>, ResidencyError> {
        self.check(&range)?;
        Ok(self.current(side).missing(range))
    }

    /// Record a copy of `range` from the other side to `side`. Every key of `range` must be current on the other side.
    pub fn copied_to(&mut self, side: Side, range: Range<usize>) -> Result<(), ResidencyError> {
        self.check(&range)?;
        let (from, target, source) = match side {
            Side::Host => (Side::Device, &mut self.host, &self.device),
            Side::Device => (Side::Host, &mut self.device, &self.host),
        };
        if let Some(part) = source.missing(range.clone()).into_iter().next() {
            return Err(ResidencyError::Stale { from, range: part });
        }
        target.insert(range);
        Ok(())
    }

    /// Record a write of `range` on `side`: its copy there is current and the other copy is stale.
    pub fn written(&mut self, side: Side, range: Range<usize>) -> Result<(), ResidencyError> {
        self.check(&range)?;
        let (target, other) = match side {
            Side::Host => (&mut self.host, &mut self.device),
            Side::Device => (&mut self.device, &mut self.host),
        };
        target.insert(range.clone());
        other.remove(range);
        Ok(())
    }
}
