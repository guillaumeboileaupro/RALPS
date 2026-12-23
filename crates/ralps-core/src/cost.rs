use std::num::NonZeroUsize;

/// Target number of keys per child, and the limit above which a child is overloaded (METHOD.md,
/// Section 5).
///
/// For n keys, p workers and an overdecomposition factor k, the target is C = ceil(n / (k p)). A child
/// is overloaded when it has more than (1 + tolerance) C keys. The arithmetic is exact and cannot
/// overflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetLoad {
    target: u64,
    tolerance_percent: u32,
}

impl TargetLoad {
    pub fn new(
        keys: u64,
        workers: NonZeroUsize,
        overdecomposition: NonZeroUsize,
        tolerance_percent: u32,
    ) -> Self {
        // Both factors fit in 64 bits, so their product fits in 128 bits.
        let parts = workers.get() as u128 * overdecomposition.get() as u128;
        let target = u128::from(keys).div_ceil(parts) as u64;
        Self {
            target,
            tolerance_percent,
        }
    }

    /// The target C.
    pub fn target(&self) -> u64 {
        self.target
    }

    /// Largest number of keys that is not overloaded: floor(C (100 + tolerance) / 100).
    pub fn limit(&self) -> u128 {
        u128::from(self.target) * (100 + u128::from(self.tolerance_percent)) / 100
    }

    pub fn is_overloaded(&self, keys: u64) -> bool {
        u128::from(keys) > self.limit()
    }
}

/// Uncalibrated estimate of the time of a node, in arbitrary work units (METHOD.md, Sections 5 and 11).
///
/// The coefficients weigh one comparison of the leaf sort, one boundary comparison of the count and
/// scatter searches, one key access of the four passes of a split (Lemma 8), and one cell of
/// metadata. The defaults are all 1. They carry no performance claim and must be calibrated by
/// measurement. A coefficient that is negative, NaN or infinite makes [`SplitEstimate::accepts`]
/// false.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CostModel {
    pub workers: NonZeroUsize,
    pub comparison: f64,
    pub search: f64,
    pub movement: f64,
    pub cell: f64,
}

impl Default for CostModel {
    fn default() -> Self {
        Self {
            workers: NonZeroUsize::MIN,
            comparison: 1.0,
            search: 1.0,
            movement: 1.0,
            cell: 1.0,
        }
    }
}

impl CostModel {
    /// Time of a leaf sort of `keys` keys on one worker: `comparison * m * log2(m)`.
    pub fn leaf(&self, keys: u64) -> f64 {
        if keys < 2 {
            return 0.0;
        }
        let keys = keys as f64;
        self.comparison * keys * keys.log2()
    }

    /// Work of profiling and scattering `keys` keys into `cells` cells: one search of
    /// `log2(cells)` comparisons per key in the count and in the scatter, four key accesses per key,
    /// and the metadata of the cells.
    pub fn split(&self, keys: u64, cells: usize) -> f64 {
        let keys = keys as f64;
        let searches = 2.0 * keys * (cells.max(1) as f64).log2();
        self.search * searches + self.movement * 4.0 * keys + self.cell * cells as f64
    }

    /// The score of one node of `keys` keys in a block whose target load is `block_target`.
    ///
    /// A node above the overload limit of the block is large: all the workers split it, and its children
    /// are spread over them, so the score keeps every worker. Any other node is one task, which one worker
    /// splits and whose children it sorts, so the score has one worker. Without this, the split of a small
    /// node looks `workers` times cheaper than it is. The choice depends only on the sizes, not on the
    /// schedule.
    pub fn for_node(&self, keys: u64, block_target: &TargetLoad) -> Self {
        if block_target.is_overloaded(keys) {
            *self
        } else {
            Self {
                workers: NonZeroUsize::MIN,
                ..*self
            }
        }
    }

    /// True when every coefficient is finite and not negative.
    pub fn is_valid(&self) -> bool {
        [self.comparison, self.search, self.movement, self.cell]
            .iter()
            .all(|coefficient| coefficient.is_finite() && *coefficient >= 0.0)
    }

    /// Estimate a split of a node into bins with the given counts, in ascending order. With an invalid
    /// model, the cost is NaN, so the split is rejected.
    pub fn estimate(&self, counts: &[u64]) -> SplitEstimate {
        let workers = self.workers.get() as f64;
        let keys: u128 = counts.iter().map(|&count| u128::from(count)).sum();
        let keys = u64::try_from(keys).unwrap_or(u64::MAX);
        let leaves: Vec<f64> = counts.iter().map(|&count| self.leaf(count)).collect();
        let total: f64 = leaves.iter().sum();
        let largest = leaves.iter().copied().fold(0.0, f64::max);
        SplitEstimate {
            nonempty_bins: counts.iter().filter(|&&count| count > 0).count(),
            before: self.leaf(keys),
            after: (total / workers).max(largest),
            cost: if self.is_valid() {
                self.split(keys, counts.len()) / workers
            } else {
                f64::NAN
            },
        }
    }
}

/// Predicted times of one node with and without a split.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitEstimate {
    pub nonempty_bins: usize,
    /// Leaf sort of the whole node on one worker.
    pub before: f64,
    /// Leaf sorts of the children on all workers: their total work divided by the workers, or the
    /// largest child if it takes longer.
    pub after: f64,
    /// Profiling and scatter of the node, divided by the workers.
    pub cost: f64,
}

impl SplitEstimate {
    pub fn savings(&self) -> f64 {
        self.before - self.after
    }

    /// Predicted time of the node if it is split. Among candidates, the smallest is the best.
    pub fn predicted(&self) -> f64 {
        self.cost + self.after
    }

    /// A split makes progress only if it has at least two nonempty bins (R08, Lemma 6).
    pub fn makes_progress(&self) -> bool {
        self.nonempty_bins >= 2
    }

    /// Accept the split only if it makes progress, every estimate is finite and `savings > cost`. NaN
    /// and infinite estimates therefore reject the split (R08).
    pub fn accepts(&self) -> bool {
        let finite = [self.before, self.after, self.cost]
            .iter()
            .all(|value| value.is_finite());
        self.makes_progress() && finite && self.savings() > self.cost
    }
}
