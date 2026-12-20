use crate::{Bounds, CostModel, Partition, SortConfig, SortKey, SplitEstimate};

/// Why a node is a leaf (METHOD.md, Section 7, R08). None of these reasons is an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeafReason {
    /// The node has no key or one key.
    AtMostOneKey,
    /// Every key has the same bits, so the node is already sorted.
    Constant,
    /// The node has at most `small_node_keys` keys.
    Small,
    /// The node is at `max_depth`.
    DepthLimit,
    /// No candidate has two nonempty bins, so a split would not make any child smaller (Lemma 6).
    NoProgress,
    /// Some candidate makes progress, but none has savings above its cost.
    NotProfitable,
    /// The scratch array and the metadata exceed the memory budget, or the memory is not available, so
    /// the whole block is one leaf (R14).
    MemoryBudget,
}

impl LeafReason {
    /// True when the keys of the leaf must still be sorted. A leaf with at most one key or with
    /// constant keys is already sorted.
    pub fn needs_sort(self) -> bool {
        !matches!(self, Self::AtMostOneKey | Self::Constant)
    }
}

/// Return why a node must be a leaf before it is profiled, or `None` when it may be split.
///
/// `bounds` must be the bounds of the `keys` keys of the node, and the root has depth 0. The checks
/// are made in this order: at most one key, constant keys, a small node, the depth limit. A constant
/// node is therefore never sorted, even when it is small or at the depth limit.
pub fn check_node<K: SortKey>(
    bounds: &Bounds<K>,
    keys: usize,
    depth: usize,
    config: &SortConfig,
) -> Option<LeafReason> {
    if keys <= 1 {
        return Some(LeafReason::AtMostOneKey);
    }
    if bounds.overall().is_none_or(|range| range.is_constant()) {
        return Some(LeafReason::Constant);
    }
    if keys <= config.small_node_keys() {
        return Some(LeafReason::Small);
    }
    if depth >= config.max_depth() {
        return Some(LeafReason::DepthLimit);
    }
    None
}

/// Choose the split of a profiled node, or return why it is a leaf.
///
/// The accepted candidate with the smallest predicted time is chosen, as in
/// [`crate::choose_partition`]. Without such a candidate, the reason is
/// [`LeafReason::NoProgress`] when no candidate has two nonempty bins, and
/// [`LeafReason::NotProfitable`] otherwise.
pub fn choose_split(
    model: &CostModel,
    candidates: &[Partition],
) -> Result<(usize, SplitEstimate), LeafReason> {
    if let Some(choice) = crate::choose_partition(model, candidates) {
        return Ok(choice);
    }
    let progress = candidates
        .iter()
        .any(|candidate| model.estimate(candidate.counts()).makes_progress());
    Err(if progress {
        LeafReason::NotProfitable
    } else {
        LeafReason::NoProgress
    })
}
