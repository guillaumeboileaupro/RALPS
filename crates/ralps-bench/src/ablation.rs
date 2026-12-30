//! Matched ablations of the grid (P11.3, BENCHMARKS.md).
//!
//! [`ablation_sort`] is one recursion for every variant: at each node it computes the local bounds, applies the leaf
//! rules of [`check_node`], builds one grid, counts its cells exactly, scatters the keys by cell and recurses into
//! each cell. Only the grid changes between the variants, and each has about the number of cells of the union grid
//! of the same node:
//!
//! - [`GridVariant::Union`]: the union of the linear and geometric grids of B intervals, at most 2B - 1 cells per
//!   region.
//! - [`GridVariant::Linear`]: recursive linear splitting with local bounds, 2B - 1 intervals per region.
//! - [`GridVariant::Geometric`]: the geometric grid alone, 2B - 1 intervals per region.
//! - [`GridVariant::Sampled`]: sampled splitters, the quantiles of a sample of 16 keys per cell, as many bins as the
//!   union grid has cells.
//! - [`GridVariant::Prefix`]: the leading digit of the ordered encoding, the smallest width whose 2^bits values cover
//!   the cells of the union grid. On floats it is the floating-point prefix grid of Lemma 11.
//!
//! There is no score, no coalescing and no fallback: a node whose grid puts every key in one cell is a leaf. The
//! recursion of RALPS, which chooses among these candidates, is timed beside them by [`time_ablation`].

use std::fmt;
use std::time::Instant;

use ralps_core::{
    check_node, quantile_candidates, radix_candidates, reference_sort, sample_keys, sort_block,
    BlockGrid, BlockSettings, Bounds, ConfigError, ContractViolation, Histogram, LeafReason,
    SortConfig, SortKey, SortParameters, MAX_DIGIT_BITS,
};

use crate::random::SplitMix64;
use crate::{check_output, CellFailure};

/// Keys of the sample of [`GridVariant::Sampled`] per bin, the same as the sample grid of the recursion.
pub const SAMPLE_KEYS_PER_CELL: usize = ralps_core::SAMPLE_KEYS_PER_CELL;

/// The grid of every node of [`ablation_sort`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridVariant {
    Union,
    Linear,
    Geometric,
    Sampled,
    Prefix,
}

impl GridVariant {
    pub const ALL: [Self; 5] = [
        Self::Union,
        Self::Linear,
        Self::Geometric,
        Self::Sampled,
        Self::Prefix,
    ];
}

impl fmt::Display for GridVariant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Union => "union",
            Self::Linear => "linear",
            Self::Geometric => "geometric",
            Self::Sampled => "sampled-splitters",
            Self::Prefix => "prefix",
        })
    }
}

/// The configurations of the variants: the union grid with B intervals, the single grids with 2B - 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AblationConfig {
    union: SortConfig,
    wide: SortConfig,
}

impl AblationConfig {
    /// The variants of `config`. An error when 2B - 1 intervals do not pass validation with the same node, chunk
    /// and depth limits.
    pub fn new(config: &SortConfig) -> Result<Self, ConfigError> {
        let wide = SortParameters {
            grid_intervals: config.max_region_cells(),
            small_node_keys: config.small_node_keys(),
            chunk_keys: config.chunk_keys(),
            max_depth: config.max_depth(),
        }
        .validate()?;
        Ok(Self {
            union: *config,
            wide,
        })
    }

    pub fn config(&self) -> &SortConfig {
        &self.union
    }
}

/// What [`ablation_sort`] did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AblationStats {
    /// Nodes that were split.
    pub splits: usize,
    /// Leaves, the empty block included.
    pub leaves: usize,
    /// Largest depth of a leaf; the root has depth 0.
    pub depth: usize,
    /// Keys of the largest leaf that needed a sort.
    pub largest_sorted_leaf: usize,
    /// Leaves whose grid put every key in one cell.
    pub stalled: usize,
    /// Cells of the grids of the split nodes.
    pub cells: usize,
    /// Cells of the union grids of the same nodes, the target of the match.
    pub union_cells: usize,
    /// Keys written by the scatters, each scatter counting its copy back.
    pub moved_keys: usize,
}

/// Sort `keys` with the recursion of the module and the grid `variant`. The output has the bits of
/// [`reference_sort`]. A [`ContractViolation`] is a defect.
pub fn ablation_sort<K: SortKey>(
    keys: &mut [K],
    variant: GridVariant,
    config: &AblationConfig,
) -> Result<AblationStats, ContractViolation> {
    let mut stats = AblationStats::default();
    let mut scratch = keys.to_vec();
    node(keys, &mut scratch, 0, variant, config, &mut stats)?;
    Ok(stats)
}

fn leaf<K: SortKey>(
    keys: &mut [K],
    depth: usize,
    reason: Option<LeafReason>,
    stats: &mut AblationStats,
) {
    stats.leaves += 1;
    stats.depth = stats.depth.max(depth);
    if reason.is_none_or(LeafReason::needs_sort) {
        reference_sort(keys);
        stats.largest_sorted_leaf = stats.largest_sorted_leaf.max(keys.len());
    }
}

/// Bits of the digit of [`GridVariant::Prefix`]: the fewest with at least `cells` values, within the limits of
/// [`radix_candidates`].
pub fn prefix_bits(cells: usize) -> u32 {
    let bits = usize::BITS - cells.saturating_sub(1).leading_zeros();
    bits.clamp(1, MAX_DIGIT_BITS)
}

fn grid<K: SortKey>(
    keys: &[K],
    bounds: &Bounds<K>,
    variant: GridVariant,
    union: BlockGrid<K>,
    config: &AblationConfig,
) -> BlockGrid<K> {
    let cells = union.cell_count();
    match variant {
        GridVariant::Union => union,
        GridVariant::Linear => BlockGrid::linear(bounds, &config.wide),
        GridVariant::Geometric => BlockGrid::geometric(bounds, &config.wide),
        GridVariant::Sampled => {
            let sample = sample_keys(keys, cells.saturating_mul(SAMPLE_KEYS_PER_CELL));
            BlockGrid::from_candidates(bounds, &quantile_candidates(&sample, cells))
        }
        GridVariant::Prefix => {
            BlockGrid::from_candidates(bounds, &radix_candidates(bounds, prefix_bits(cells)))
        }
    }
}

fn node<K: SortKey>(
    keys: &mut [K],
    scratch: &mut [K],
    depth: usize,
    variant: GridVariant,
    config: &AblationConfig,
    stats: &mut AblationStats,
) -> Result<(), ContractViolation> {
    let bounds = Bounds::of(keys);
    if let Some(reason) = check_node(&bounds, keys.len(), depth, &config.union) {
        leaf(keys, depth, Some(reason), stats);
        return Ok(());
    }
    let union = BlockGrid::union(&bounds, &config.union);
    let union_cells = union.cell_count();
    let grid = grid(keys, &bounds, variant, union, config);
    let histogram = Histogram::count(&grid, keys)?;
    let counts = histogram.counts();
    if counts.iter().all(|&count| count < keys.len() as u64) {
        stats.splits += 1;
        stats.cells += grid.cell_count();
        stats.union_cells += union_cells;
    } else {
        stats.stalled += 1;
        leaf(keys, depth, None, stats);
        return Ok(());
    }
    // Start of each cell in the scatter.
    let mut next = Vec::with_capacity(counts.len());
    let mut start = 0_usize;
    for &count in counts {
        next.push(start);
        start += count as usize;
    }
    let ends: Vec<usize> = next
        .iter()
        .zip(counts)
        .map(|(&start, &count)| start + count as usize)
        .collect();
    for &key in keys.iter() {
        let cell = grid.cell_of(key)?;
        let exhausted = ContractViolation::RangeExhausted {
            worker: 0,
            bin: cell,
        };
        let position = next.get_mut(cell).ok_or(exhausted)?;
        if *position >= ends[cell] {
            return Err(exhausted);
        }
        scratch[*position] = key;
        *position += 1;
    }
    keys.copy_from_slice(scratch);
    stats.moved_keys += 2 * keys.len();
    let mut start = 0;
    for &end in &ends {
        if end > start {
            node(
                &mut keys[start..end],
                &mut scratch[start..end],
                depth + 1,
                variant,
                config,
                stats,
            )?;
        }
        start = end;
    }
    Ok(())
}

/// One sorter of [`time_ablation`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AblationSorter {
    /// The unstable sort of the standard library.
    Reference,
    /// The sequential recursion of RALPS, with its score, coalescing and fallback grids.
    Ralps,
    /// [`ablation_sort`] with one grid.
    Grid(GridVariant),
}

impl fmt::Display for AblationSorter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reference => f.write_str("std"),
            Self::Ralps => f.write_str("ralps"),
            Self::Grid(variant) => write!(f, "{variant}"),
        }
    }
}

/// Times and recursion of one sorter on one input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AblationMeasurement {
    pub sorter_name: String,
    /// Time of each measured repetition, in order.
    pub elapsed_ns: Vec<u64>,
    /// The recursion of a grid variant; `None` for `std` and RALPS.
    pub stats: Option<AblationStats>,
    /// Split nodes of RALPS; `None` for the other sorters.
    pub ralps_splits: Option<usize>,
}

/// Why [`time_ablation`] gives no result.
#[derive(Debug, Clone, PartialEq)]
pub enum AblationError {
    /// 2B - 1 intervals do not pass validation.
    Config(ConfigError),
    Internal(String, ContractViolation),
    WrongOutput(String, CellFailure),
}

impl fmt::Display for AblationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(error) => {
                write!(f, "the single grids have no valid configuration: {error:?}")
            }
            Self::Internal(sorter, violation) => {
                write!(f, "{sorter} broke a contract: {violation:?}")
            }
            Self::WrongOutput(sorter, failure) => {
                write!(f, "the output of {sorter} is wrong: {failure}")
            }
        }
    }
}

impl std::error::Error for AblationError {}

/// Run one sorter on `work` and return its recursion.
fn run<K: SortKey>(
    sorter: AblationSorter,
    work: &mut [K],
    settings: &BlockSettings,
    config: &AblationConfig,
) -> Result<(Option<AblationStats>, Option<usize>), ContractViolation> {
    match sorter {
        AblationSorter::Reference => {
            reference_sort(work);
            Ok((None, None))
        }
        AblationSorter::Ralps => Ok((None, Some(sort_block(work, settings, |_| {})?.splits))),
        AblationSorter::Grid(variant) => Ok((Some(ablation_sort(work, variant, config)?), None)),
    }
}

/// Time `sorters` on `keys`: `warmups` rounds, then `repetitions` measured rounds, the sorters in a random order in
/// each round. Each output is checked against the bits of the reference sort outside the timed region; the copy of
/// the input is not timed. RALPS runs with `settings`, the variants with its grid configuration.
pub fn time_ablation<K: SortKey>(
    keys: &[K],
    settings: &BlockSettings,
    sorters: &[AblationSorter],
    warmups: usize,
    repetitions: usize,
    seed: u64,
) -> Result<Vec<AblationMeasurement>, AblationError> {
    let config = AblationConfig::new(&settings.config).map_err(AblationError::Config)?;
    let mut expected = keys.to_vec();
    reference_sort(&mut expected);
    let mut results: Vec<AblationMeasurement> = sorters
        .iter()
        .map(|sorter| AblationMeasurement {
            sorter_name: sorter.to_string(),
            elapsed_ns: Vec::new(),
            stats: None,
            ralps_splits: None,
        })
        .collect();
    let mut random = SplitMix64::new(seed);
    let mut order: Vec<usize> = (0..sorters.len()).collect();
    let mut work = keys.to_vec();
    for round in 0..warmups + repetitions {
        for last in (1..order.len()).rev() {
            order.swap(last, random.up_to(last as u64) as usize);
        }
        for &index in &order {
            let sorter = sorters[index];
            work.copy_from_slice(keys);
            let start = Instant::now();
            let recursion = run(sorter, &mut work, settings, &config);
            let elapsed = start.elapsed();
            let (stats, splits) = recursion
                .map_err(|violation| AblationError::Internal(sorter.to_string(), violation))?;
            check_output(keys, &expected, &work)
                .map_err(|failure| AblationError::WrongOutput(sorter.to_string(), failure))?;
            let result = &mut results[index];
            result.stats = stats;
            result.ralps_splits = splits;
            if round >= warmups {
                // 2^64 ns are more than 500 years.
                result.elapsed_ns.push(elapsed.as_nanos() as u64);
            }
        }
    }
    Ok(results)
}
