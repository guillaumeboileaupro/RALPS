//! Sort API of RALPS. Only the reference sort is available. The sequential recursion of
//! `ralps-core` is not part of this API yet.
#![forbid(unsafe_code)]

pub use ralps_core::{reference_sort, SortKey};

#[cfg(test)]
mod tests {
    #[test]
    fn reference_handles_duplicates() {
        let mut a = [9, 0, 3, 3, u64::MAX];
        super::reference_sort(&mut a);
        assert_eq!(a, [0, 3, 3, 9, u64::MAX]);
    }
}
