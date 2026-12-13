use ralps_core::{reference_sort, SortKey};

/// Arrange the keys of another generator in ascending total order.
///
/// The result has the same keys with their original bits. It is already a valid sorted output.
pub fn ascending<K: SortKey>(mut keys: Vec<K>) -> Vec<K> {
    reference_sort(&mut keys);
    keys
}

/// Arrange the keys of another generator in descending total order.
///
/// The result has the same keys with their original bits. Keys are sorted first, so this is not a
/// simple reversal of the input.
pub fn descending<K: SortKey>(keys: Vec<K>) -> Vec<K> {
    let mut keys = ascending(keys);
    keys.reverse();
    keys
}
