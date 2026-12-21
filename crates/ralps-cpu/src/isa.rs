use std::error::Error;
use std::fmt;

/// Instruction sets for which the CPU backend can have separate code, from the slowest to the fastest.
///
/// A value is only a name. It does not say that the processor has the instructions, which is the role
/// of [`SupportedIsa`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Isa {
    /// The reference code, which runs on every processor.
    Scalar,
    /// 256-bit integer vectors of x86 processors. It promises only the feature `avx2` and the features
    /// that it includes, so not `bmi2` or `fma`.
    Avx2,
}

impl Isa {
    /// Every instruction set, from the slowest to the fastest.
    pub const ALL: [Self; 2] = [Self::Scalar, Self::Avx2];

    /// Whether the processor has the instructions and the operating system saves their registers.
    fn is_supported(self) -> bool {
        match self {
            Self::Scalar => true,
            #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
            Self::Avx2 => std::arch::is_x86_feature_detected!("avx2"),
            #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
            Self::Avx2 => false,
        }
    }
}

impl fmt::Display for Isa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Scalar => "scalar",
            Self::Avx2 => "avx2",
        })
    }
}

/// The requested instruction set is not supported on this machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsupportedIsa(pub Isa);

impl fmt::Display for UnsupportedIsa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "this machine does not support {}", self.0)
    }
}

impl Error for UnsupportedIsa {}

/// An instruction set that this machine supports.
///
/// Only a check at run time creates a value, so code that receives one can use the instructions. The
/// same program therefore runs on processors with and without them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SupportedIsa(Isa);

impl SupportedIsa {
    /// The fastest supported instruction set. It is [`Isa::Scalar`] when there is no other.
    pub fn detect() -> Self {
        Self(fastest(Isa::is_supported))
    }

    /// Request one instruction set, for a test or a comparison. An unsupported one is an error, and is
    /// never replaced by another one.
    pub fn new(isa: Isa) -> Result<Self, UnsupportedIsa> {
        requested(isa, Isa::is_supported).map(Self)
    }

    pub fn isa(self) -> Isa {
        self.0
    }
}

fn fastest(is_supported: impl Fn(Isa) -> bool) -> Isa {
    let mut fastest_first = Isa::ALL.into_iter().rev();
    fastest_first
        .find(|&isa| is_supported(isa))
        .unwrap_or(Isa::Scalar)
}

fn requested(isa: Isa, is_supported: impl Fn(Isa) -> bool) -> Result<Isa, UnsupportedIsa> {
    if is_supported(isa) {
        Ok(isa)
    } else {
        Err(UnsupportedIsa(isa))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fastest_supported_set_is_chosen() {
        assert_eq!(fastest(|_| true), Isa::Avx2);
        assert_eq!(fastest(|isa| isa == Isa::Scalar), Isa::Scalar);
        assert_eq!(fastest(|_| false), Isa::Scalar);
    }

    #[test]
    fn an_unsupported_request_is_not_replaced() {
        let only_scalar = |isa| isa == Isa::Scalar;
        let error = UnsupportedIsa(Isa::Avx2);
        assert_eq!(requested(Isa::Avx2, only_scalar), Err(error));
        assert_eq!(requested(Isa::Scalar, only_scalar), Ok(Isa::Scalar));
        assert_eq!(requested(Isa::Avx2, |_| true), Ok(Isa::Avx2));
    }

    #[test]
    fn sets_are_listed_from_the_slowest_to_the_fastest() {
        assert!(Isa::ALL.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(Isa::ALL[0], Isa::Scalar);
    }
}
