//! Uncertainty of measured times (P11.5, BENCHMARKS.md).
//!
//! [`median_interval`] gives a confidence interval of the median of repeated times without assuming their
//! distribution: two order statistics of the sample, chosen with the binomial law. [`speedup_interval`] gives a
//! percentile bootstrap interval of the ratio of two medians, with a seeded generator so that a file always gives the
//! same interval. Both describe the repetitions of one run: they do not cover the drift between runs.

use std::fmt;

use crate::random::SplitMix64;
use crate::scaling::quartiles;

/// Confidence level of the intervals of the reports.
pub const CONFIDENCE: f64 = 0.95;
/// Bootstrap resamples of [`speedup_interval`] in the reports.
pub const BOOTSTRAP_RESAMPLES: usize = 10_000;

/// Why an interval cannot be computed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UncertaintyError {
    /// The level is not strictly between 0 and 1.
    InvalidLevel(f64),
    /// A sample has no value.
    NoValues,
    /// Even the smallest and largest values cover the median with less than the level: `coverage` is what they give.
    TooFewValues { count: usize, coverage: f64 },
    /// The bootstrap was asked for no resample.
    NoResamples,
    /// A time of the divisor is zero, so a resampled ratio would be infinite.
    ZeroTime,
}

impl fmt::Display for UncertaintyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLevel(level) => write!(formatter, "level {level} is not between 0 and 1"),
            Self::NoValues => write!(formatter, "no value"),
            Self::TooFewValues { count, coverage } => {
                write!(
                    formatter,
                    "{count} values cover the median with only {coverage:.4}"
                )
            }
            Self::NoResamples => write!(formatter, "no bootstrap resample"),
            Self::ZeroTime => write!(formatter, "a time of the divisor is zero"),
        }
    }
}

impl std::error::Error for UncertaintyError {}

/// The median of a sample and an interval of order statistics around it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MedianInterval {
    /// The median, interpolated between the two middle values of an even sample.
    pub median: f64,
    /// The `rank`-th smallest and the `rank`-th largest values.
    pub low: u64,
    pub high: u64,
    /// Rank of `low`, from 1.
    pub rank: usize,
    /// Probability that the interval contains the median of the distribution, for independent repetitions:
    /// 1 - 2 P(B < rank) with B binomial of the count and 1/2. At least the level, and exact.
    pub coverage: f64,
}

/// The confidence interval of the median of `values` with the narrowest pair of order statistics that covers at
/// least `level`.
pub fn median_interval(values: &[u64], level: f64) -> Result<MedianInterval, UncertaintyError> {
    check_level(level)?;
    let count = values.len();
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let [_, median, _] = quartiles(&sorted).ok_or(UncertaintyError::NoValues)?;
    // P(B = below) in logarithms, so that large counts do not underflow 2^-count.
    let log_half = -(count as f64) * std::f64::consts::LN_2;
    let mut log_choose = 0.0;
    let mut tail = 0.0;
    let mut best = None;
    for rank in 1..=count / 2 {
        let below = rank - 1;
        if below > 0 {
            log_choose += ((count - below + 1) as f64).ln() - (below as f64).ln();
        }
        tail += (log_choose + log_half).exp();
        let coverage = 1.0 - 2.0 * tail;
        if coverage < level {
            break;
        }
        best = Some((rank, coverage));
    }
    let (rank, coverage) = best.ok_or(UncertaintyError::TooFewValues {
        count,
        coverage: extreme_coverage(count),
    })?;
    Ok(MedianInterval {
        median,
        low: sorted[rank - 1],
        high: sorted[count - rank],
        rank,
        coverage,
    })
}

/// Coverage of the smallest and largest of `count` values, at least one: 1 - 2^(1 - count), so 0 for one value.
fn extreme_coverage(count: usize) -> f64 {
    1.0 - (-((count - 1) as f64) * std::f64::consts::LN_2).exp()
}

/// How a sorter compares with the baseline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The whole interval of the speedup is above 1.
    Faster,
    /// The whole interval is below 1.
    Slower,
    /// The interval contains 1.
    Undecided,
}

impl fmt::Display for Verdict {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Faster => "faster",
            Self::Slower => "slower",
            Self::Undecided => "undecided",
        })
    }
}

/// The speedup of a sorter over a baseline and its bootstrap interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedupInterval {
    /// Median of the baseline divided by the median of the sorter: above 1 when the sorter is faster.
    pub speedup: f64,
    pub low: f64,
    pub high: f64,
}

impl SpeedupInterval {
    pub fn verdict(&self) -> Verdict {
        if self.low > 1.0 {
            Verdict::Faster
        } else if self.high < 1.0 {
            Verdict::Slower
        } else {
            Verdict::Undecided
        }
    }
}

/// The percentile bootstrap interval at `level` of median(`baseline`) / median(`times`). Each of the `resamples`
/// draws both samples again with replacement, independently, from the generator seeded with `seed`.
pub fn speedup_interval(
    baseline: &[u64],
    times: &[u64],
    level: f64,
    resamples: usize,
    seed: u64,
) -> Result<SpeedupInterval, UncertaintyError> {
    check_level(level)?;
    if baseline.is_empty() || times.is_empty() {
        return Err(UncertaintyError::NoValues);
    }
    if times.contains(&0) {
        return Err(UncertaintyError::ZeroTime);
    }
    if resamples == 0 {
        return Err(UncertaintyError::NoResamples);
    }
    let speedup = sorted_median(&mut baseline.to_vec()) / sorted_median(&mut times.to_vec());
    let mut random = SplitMix64::new(seed);
    let mut base_draw = vec![0; baseline.len()];
    let mut draw = vec![0; times.len()];
    let mut ratios = Vec::with_capacity(resamples);
    for _ in 0..resamples {
        resample(baseline, &mut base_draw, &mut random);
        resample(times, &mut draw, &mut random);
        ratios.push(sorted_median(&mut base_draw) / sorted_median(&mut draw));
    }
    ratios.sort_unstable_by(f64::total_cmp);
    let tail = (1.0 - level) / 2.0;
    Ok(SpeedupInterval {
        speedup,
        low: quantile(&ratios, tail),
        high: quantile(&ratios, 1.0 - tail),
    })
}

fn check_level(level: f64) -> Result<(), UncertaintyError> {
    if level > 0.0 && level < 1.0 {
        Ok(())
    } else {
        Err(UncertaintyError::InvalidLevel(level))
    }
}

/// Fill `draw` with values of `values` drawn with replacement.
fn resample(values: &[u64], draw: &mut [u64], random: &mut SplitMix64) {
    let last = values.len() as u64 - 1;
    for slot in draw.iter_mut() {
        *slot = values[random.up_to(last) as usize];
    }
}

/// The median of values that are not empty; sorts them.
fn sorted_median(values: &mut [u64]) -> f64 {
    values.sort_unstable();
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle] as f64
    } else {
        (values[middle - 1] as f64 + values[middle] as f64) / 2.0
    }
}

/// The quantile `probability` of sorted values that are not empty, interpolated linearly between ranks.
fn quantile(sorted: &[f64], probability: f64) -> f64 {
    let position = (sorted.len() - 1) as f64 * probability;
    let low = sorted[position.floor() as usize];
    let high = sorted[position.ceil() as usize];
    low + (high - low) * position.fract()
}
