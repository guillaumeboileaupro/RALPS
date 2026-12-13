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
    /// The center of a normal or lognormal distribution does not round to a valid key.
    CenterOutsideKeyRange,
    /// The standard deviation is negative, not finite or wider than the key range.
    InvalidDeviation,
    /// The mean of an exponential distribution or the minimum of a Pareto distribution is not valid.
    InvalidScale,
    /// A Pareto shape or a Zipf exponent is not positive and finite, or most Pareto values would be
    /// outside the key range.
    InvalidShape,
    /// The number of Zipf ranks is zero or too large for the key type.
    InvalidRankCount,
    /// There is no mode, value or range to choose from.
    NothingToChoose,
    /// A mode weight is not positive, or the sum of the weights is not finite.
    InvalidWeight,
}

impl fmt::Display for GeneratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NonFiniteBound => "bounds must be finite",
            Self::ReversedBounds => "the low bound is greater than the high bound",
            Self::LowBoundWithoutLogarithm => {
                "the low bound of a logarithmic range must be positive and not subnormal"
            }
            Self::CenterOutsideKeyRange => "the center of the distribution is not a valid key",
            Self::InvalidDeviation => {
                "the standard deviation must be from 0 to the width of the key range"
            }
            Self::InvalidScale => "the scale must be positive and inside the key range",
            Self::InvalidShape => "the shape must be positive, finite and suited to the key range",
            Self::InvalidRankCount => "the key type cannot represent this number of ranks",
            Self::NothingToChoose => "at least one mode, value or range is required",
            Self::InvalidWeight => "weights must be positive and have a finite sum",
        })
    }
}

impl Error for GeneratorError {}
