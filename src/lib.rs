#![forbid(unsafe_code)]
/// Reference baseline, not the RALPS implementation.
pub fn reference_sort(values: &mut [u64]) {
    values.sort_unstable();
}
#[cfg(test)]
mod tests {
    #[test]
    fn reference_handles_duplicates() {
        let mut a = [9, 0, 3, 3, u64::MAX];
        super::reference_sort(&mut a);
        assert_eq!(a, [0, 3, 3, 9, u64::MAX]);
    }
}
