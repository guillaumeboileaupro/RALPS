use crate::SortKey;

/// Ordered regions of METHOD.md, Section 10. The variants are in ascending key order.
///
/// Integer keys use only `Negative`, `Zero` and `Positive`. `Zero` contains both float zeros.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Region {
    NegativeNan,
    NegativeInfinity,
    /// Negative integers or negative finite floats.
    Negative,
    Zero,
    /// Positive integers or positive finite floats.
    Positive,
    PositiveInfinity,
    PositiveNan,
}

impl Region {
    /// Every region in ascending key order.
    pub const ALL: [Self; 7] = [
        Self::NegativeNan,
        Self::NegativeInfinity,
        Self::Negative,
        Self::Zero,
        Self::Positive,
        Self::PositiveInfinity,
        Self::PositiveNan,
    ];
}

/// Smallest and largest key of a nonempty set, in the total order.
#[derive(Debug, Clone, Copy)]
pub struct KeyRange<K> {
    min: K,
    max: K,
}

impl<K: SortKey> KeyRange<K> {
    pub fn min(&self) -> K {
        self.min
    }

    pub fn max(&self) -> K {
        self.max
    }

    /// True when every key in the set has the same bits.
    pub fn is_constant(&self) -> bool {
        self.min.total_order(&self.max).is_eq()
    }

    fn union(self, other: Self) -> Self {
        Self {
            min: if other.min.total_order(&self.min).is_lt() {
                other.min
            } else {
                self.min
            },
            max: if other.max.total_order(&self.max).is_gt() {
                other.max
            } else {
                self.max
            },
        }
    }
}

/// Bounds of each region of a block (R03).
///
/// [`Bounds::merge`] is associative and commutative, and [`Bounds::EMPTY`] is its identity. Chunks can
/// therefore be reduced in any order.
#[derive(Debug, Clone, Copy)]
pub struct Bounds<K> {
    regions: [Option<KeyRange<K>>; Region::ALL.len()],
}

impl<K: SortKey> Bounds<K> {
    pub const EMPTY: Self = Self {
        regions: [None; Region::ALL.len()],
    };

    /// Read each key once.
    pub fn of(keys: &[K]) -> Self {
        let mut bounds = Self::EMPTY;
        for &key in keys {
            bounds.extend_region(key.region(), KeyRange { min: key, max: key });
        }
        bounds
    }

    /// Bounds of the keys of both blocks.
    pub fn merge(mut self, other: Self) -> Self {
        for region in Region::ALL {
            if let Some(range) = other.region(region) {
                self.extend_region(region, range);
            }
        }
        self
    }

    /// Bounds of the keys in `region`, or `None` when the block has no such key.
    pub fn region(&self, region: Region) -> Option<KeyRange<K>> {
        self.regions[region as usize]
    }

    /// Bounds of the whole block, or `None` when it is empty.
    pub fn overall(&self) -> Option<KeyRange<K>> {
        self.regions
            .iter()
            .copied()
            .flatten()
            .reduce(KeyRange::union)
    }

    fn extend_region(&mut self, region: Region, range: KeyRange<K>) {
        let slot = &mut self.regions[region as usize];
        *slot = Some(slot.map_or(range, |current| current.union(range)));
    }
}
