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
    /// The block is already in ascending order, so it is one leaf that is not sorted again. Only the
    /// presortedness check of a block gives it (see [`presorted`]).
    Sorted,
    /// The block is in descending order, so it is one leaf that reversing sorts. Only the presortedness
    /// check of a block gives it (see [`presorted`]).
    Reversed,
    /// The block has at most `standard_max_keys` keys, so the standard sort is faster than a split and
    /// sorts it as one leaf. Only the size check of a block gives it (see
    /// [`crate::standard_leaf`]).
    Standard,
}

impl LeafReason {
    /// True when the keys of the leaf must still be sorted. A leaf with at most one key, with constant
    /// keys or in ascending order is already sorted. A reversed leaf needs sorting; reversing it is enough.
    pub fn needs_sort(self) -> bool {
        !matches!(self, Self::AtMostOneKey | Self::Constant | Self::Sorted)
    }
}

/// Return [`LeafReason::Sorted`] when the keys are in ascending order, [`LeafReason::Reversed`] when they
/// are in descending order, and `None` otherwise. Keys with at most one value are ascending.
///
/// The order is [`SortKey::total_order`], under which two keys are equal only when their bits are equal,
/// so reversing a descending block gives exactly the output of [`crate::reference_sort`]. The pass reads
/// the keys in order and stops at the first pair that rules out both directions, so an unordered block
/// costs a few comparisons and an ordered one a single read.
pub fn presorted<K: SortKey>(keys: &[K]) -> Option<LeafReason> {
    let (ascending, descending) = key_order(keys);
    order_reason(ascending, descending)
}

/// Whether the keys are in ascending and whether they are in descending order, under
/// [`SortKey::total_order`]. Both are true for keys with at most one value. The pass stops at the first
/// pair that rules out both, so it can run on parts of a block: a block is ascending when each part, with
/// the first key of the next part, is ascending.
pub fn key_order<K: SortKey>(keys: &[K]) -> (bool, bool) {
    let (mut ascending, mut descending) = (true, true);
    for pair in keys.windows(2) {
        match pair[0].total_order(&pair[1]) {
            std::cmp::Ordering::Less => descending = false,
            std::cmp::Ordering::Greater => ascending = false,
            std::cmp::Ordering::Equal => {}
        }
        if !ascending && !descending {
            break;
        }
    }
    (ascending, descending)
}

/// The leaf reason of the order found by [`key_order`]: [`LeafReason::Sorted`] when ascending,
/// [`LeafReason::Reversed`] when only descending, and `None` otherwise.
pub fn order_reason(ascending: bool, descending: bool) -> Option<LeafReason> {
    match (ascending, descending) {
        (true, _) => Some(LeafReason::Sorted),
        (false, true) => Some(LeafReason::Reversed),
        (false, false) => None,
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
