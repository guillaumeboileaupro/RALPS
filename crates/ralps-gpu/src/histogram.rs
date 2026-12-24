//! Exact number of keys in each cell of a grid, computed on the GPU (P09.3).
//!
//! The processor builds the grid and sends it as the ordered encodings of the range and of the interior boundaries of
//! each region. Each key finds its region, then its cell with the binary search of `RegionGrid::cell_of`, and adds 1
//! to the u32 counter of the cell with an atomic operation. A key outside the grid is counted apart, and then no
//! histogram is returned, as for `Histogram::count`.

use ralps_core::{BlockGrid, SortKey};
use wgpu::Buffer;

use crate::bounds::OrderedRegions;
use crate::run::{dispatch, grid_shape, run, storage, u32_bytes, u64_bytes, uniform, words_u32};
use crate::{GpuDevice, GpuError};

/// Keys per workgroup of the histogram shader.
pub const HISTOGRAM_WORKGROUP: usize = 256;

/// The grid of the keys at bindings 0 to 4, and `cell_of`, which finds the cell of a key or gives `OUTSIDE`.
pub(crate) const CELL_SEARCH: &str = "
@group(0) @binding(0) var<storage, read> keys: array<u64>;
@group(0) @binding(1) var<storage, read> firsts: array<u64>;
// For each region: 1 when the grid has it, its first cell, its first interior boundary and their number.
@group(0) @binding(2) var<storage, read> grids: array<u32>;
// For each region: the encodings of the smallest and the largest key of its grid.
@group(0) @binding(3) var<storage, read> ranges: array<u64>;
@group(0) @binding(4) var<storage, read> interior: array<u64>;

const OUTSIDE: u32 = 0xffffffffu;

fn cell_of(key: u64, slots: u32) -> u32 {
    var slot = 0u;
    for (var other = 1u; other < slots; other++) {
        if (firsts[other] <= key) {
            slot = other;
        }
    }
    let grid = slot * 4u;
    if (grids[grid] == 0u || key < ranges[slot * 2u] || key > ranges[slot * 2u + 1u]) {
        return OUTSIDE;
    }
    // The number of interior boundaries at or below the key: a boundary belongs to the cell above it.
    let start = grids[grid + 2u];
    var low = start;
    var high = start + grids[grid + 3u];
    while (low < high) {
        let middle = low + (high - low) / 2u;
        if (interior[middle] <= key) {
            low = middle + 1u;
        } else {
            high = middle;
        }
    }
    return grids[grid + 1u] + (low - start);
}
";

const HISTOGRAM_SHADER: &str = "
struct Info { keys: u32, slots: u32, unused0: u32, unused1: u32 }

@group(0) @binding(5) var<storage, read_write> counts: array<atomic<u32>>;
@group(0) @binding(6) var<storage, read_write> outside: array<atomic<u32>>;
@group(0) @binding(7) var<uniform> info: Info;

const WORKGROUP: u32 = 256u;

@compute @workgroup_size(256)
fn main(
    @builtin(workgroup_id) group_id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let index = (group_id.y * groups.x + group_id.x) * WORKGROUP + local;
    if (index >= info.keys) {
        return;
    }
    let cell = cell_of(keys[index], info.slots);
    if (cell == OUTSIDE) {
        atomicAdd(&outside[0], 1u);
    } else {
        atomicAdd(&counts[cell], 1u);
    }
}
";

/// The grid of a block as the arrays of the histogram shader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatGrid {
    pub firsts: Vec<u64>,
    pub grids: Vec<u32>,
    pub ranges: Vec<u64>,
    pub interior: Vec<u64>,
    pub cells: usize,
}

impl FlatGrid {
    /// Flatten `grid`. Its cells and boundaries must fit in u32.
    pub fn of<K: SortKey>(grid: &BlockGrid<K>) -> Result<Self, GpuError> {
        let regions = OrderedRegions::of::<K>();
        let too_large = |count: usize| GpuError::TooLarge {
            keys: count,
            max_keys: u32::MAX as usize,
        };
        let small = |count: usize| u32::try_from(count).map_err(|_| too_large(count));
        let mut flat = Self {
            firsts: regions.slots().iter().map(|&(_, first)| first).collect(),
            grids: Vec::new(),
            ranges: Vec::new(),
            interior: Vec::new(),
            cells: grid.cell_count(),
        };
        small(flat.cells)?;
        for &(region, _) in regions.slots() {
            match grid.region(region) {
                Some(cells) => {
                    let first = small(grid.region_cells(region).start)?;
                    let start = small(flat.interior.len())?;
                    let count = small(cells.interior().len())?;
                    flat.grids.extend([1, first, start, count]);
                    let range = cells.range();
                    flat.ranges
                        .extend([range.min().to_ordered(), range.max().to_ordered()]);
                    flat.interior
                        .extend(cells.interior().iter().map(|key| key.to_ordered()));
                }
                None => {
                    flat.grids.extend([0; 4]);
                    flat.ranges.extend([0; 2]);
                }
            }
        }
        small(flat.interior.len())?;
        Ok(flat)
    }

    /// The buffers of bindings 0 to 4 of [`CELL_SEARCH`]: the ordered keys, then the grid.
    pub(crate) fn search_buffers(&self, gpu: &GpuDevice, ordered: &[u64]) -> Vec<Buffer> {
        vec![
            storage(gpu, "keys", &u64_bytes(ordered)),
            storage(gpu, "firsts", &u64_bytes(&self.firsts)),
            storage(gpu, "grids", &u32_bytes(&self.grids)),
            storage(gpu, "ranges", &u64_bytes(&self.ranges)),
            storage(gpu, "interior", &u64_bytes(&self.interior)),
        ]
    }
}

/// The number of keys in each cell of `grid`, computed on the GPU. It equals the counts of `Histogram::count`, and
/// a key outside the grid is [`GpuError::KeyOutsideBounds`].
pub fn device_histogram<K: SortKey>(
    gpu: &GpuDevice,
    grid: &BlockGrid<K>,
    keys: &[K],
) -> Result<Vec<u64>, GpuError> {
    let flat = FlatGrid::of(grid)?;
    if keys.is_empty() {
        return Ok(vec![0; flat.cells]);
    }
    if flat.cells == 0 {
        return Err(GpuError::KeyOutsideBounds);
    }
    let shape = grid_shape(keys.len(), HISTOGRAM_WORKGROUP, &gpu.summary)?;
    let too_large = GpuError::TooLarge {
        keys: keys.len(),
        max_keys: u32::MAX as usize,
    };
    let count = u32::try_from(keys.len()).map_err(|_| too_large)?;
    let ordered: Vec<u64> = keys.iter().map(|key| key.to_ordered()).collect();
    let slots = flat.firsts.len() as u32;

    let mut buffers = flat.search_buffers(gpu, &ordered);
    buffers.extend([
        storage(gpu, "counts", &u32_bytes(&vec![0; flat.cells])),
        storage(gpu, "outside", &u32_bytes(&[0])),
        uniform(gpu, "info", &u32_bytes(&[count, slots])),
    ]);
    let outputs = run(gpu, |encoder| {
        let bound: Vec<_> = buffers.iter().collect();
        let source = format!("{CELL_SEARCH}{HISTOGRAM_SHADER}");
        dispatch(gpu, encoder, &source, &bound, shape);
        vec![buffers[5].clone(), buffers[6].clone()]
    })?;
    if words_u32(&outputs[1])[0] != 0 {
        return Err(GpuError::KeyOutsideBounds);
    }
    let counts = words_u32(&outputs[0]);
    Ok(counts[..flat.cells]
        .iter()
        .map(|&count| u64::from(count))
        .collect())
}
