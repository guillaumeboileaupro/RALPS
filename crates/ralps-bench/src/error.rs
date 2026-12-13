use std::error::Error;
use std::fmt;

/// Generator arguments that do not define a distribution. No key is generated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GeneratorError {
    /// A bound is NaN or infinite.
    NonFiniteBound,
    /// The low bound is after the high bound in the total order.
    ReversedBounds,
    /// The low bound of a logarithmic range is zero, negative or subnormal.
    LowBoundWithoutLogarithm,
}

impl fmt::Display for GeneratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NonFiniteBound => "bounds must be finite",
            Self::ReversedBounds => "the low bound is greater than the high bound",
            Self::LowBoundWithoutLogarithm => {
                "the low bound of a logarithmic range must be positive and not subnormal"
            }
        })
    }
}

impl Error for GeneratorError {}
