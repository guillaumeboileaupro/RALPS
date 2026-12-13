use std::error::Error;
use std::fmt;

use crate::SortKey;

/// Sort with the standard library in the R01 order. This is a baseline, not the RALPS method.
pub fn reference_sort<K: SortKey>(keys: &mut [K]) {
    keys.sort_unstable_by(K::total_order);
}

/// Reason why an output is not the sorted form of an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OracleMismatch {
    /// The output has a different number of keys.
    Length { input: usize, output: usize },
    /// The key at `index` is smaller than the key before it.
    OutOfOrder { index: usize },
    /// At least one bit pattern occurs a different number of times.
    KeysChanged,
}

impl fmt::Display for OracleMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { input, output } => {
                write!(f, "expected {input} keys, got {output}")
            }
            Self::OutOfOrder { index } => {
                write!(
                    f,
                    "the key at index {index} is smaller than the previous key"
                )
            }
            Self::KeysChanged => f.write_str("the output does not contain the input keys"),
        }
    }
}

impl Error for OracleMismatch {}

/// Check that `output` is a correct result for `input` (R01 and R02).
///
/// The check does not call [`reference_sort`]. It compares neighboring keys, then compares the sorted
/// bit patterns of both slices. It allocates a copy of the bits of each slice.
pub fn check_sorted<K: SortKey>(input: &[K], output: &[K]) -> Result<(), OracleMismatch> {
    if input.len() != output.len() {
        return Err(OracleMismatch::Length {
            input: input.len(),
            output: output.len(),
        });
    }
    let is_descent = |pair: &[K]| pair[0].total_order(&pair[1]).is_gt();
    if let Some(position) = output.windows(2).position(is_descent) {
        return Err(OracleMismatch::OutOfOrder {
            index: position + 1,
        });
    }
    if sorted_bits(input) != sorted_bits(output) {
        return Err(OracleMismatch::KeysChanged);
    }
    Ok(())
}

fn sorted_bits<K: SortKey>(keys: &[K]) -> Vec<K::Bits> {
    let mut bits: Vec<K::Bits> = keys.iter().map(|key| key.key_bits()).collect();
    bits.sort_unstable();
    bits
}
