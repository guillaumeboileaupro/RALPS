//! Stable scatter of the keys of a block into the bins of a partition, computed on the GPU (P09.4).
//!
//! The keys are cut into tiles of [`SCATTER_TILE`] keys, the workers of the GPU sort. A first pass finds the bin of
//! each key, through its cell, and its rank among the keys of the same bin earlier in its tile; it also counts the keys
//! of each bin in each tile. The exclusive scan of these counts, in the order bin then tile, gives the first position
//! of each tile in each bin, as `WorkerOffsets` does with one worker per tile. A last pass writes each key at that
//! position plus its rank. The output is therefore the stable order of the keys by bin, that of `ralps_core::scatter`.

use ralps_core::{BlockGrid, Partition, SortKey};

use crate::histogram::{FlatGrid, CELL_SEARCH};
use crate::run::{
    dispatch, grid_shape, run, storage, u32_bytes, u64_bytes, uniform, words_u32, words_u64,
};
use crate::scan::ScanPlan;
use crate::{GpuDevice, GpuError};

/// Keys per tile of the scatter: 8 rounds of 256 keys.
pub const SCATTER_TILE: usize = 2_048;

/// Most tiles ranked by one dispatch. A longer dispatch can exceed the preemption timeout of a GPU that also drives a
/// display: 640 ms on the Intel UHD Graphics, which then resets the context and loses the device.
pub const TILES_PER_DISPATCH: usize = 256;

/// Most bins of one scatter: the counters of a tile are held in shared memory.
pub const MAX_SCATTER_BINS: usize = 4_096;

const RANK_SHADER: &str = "
struct Info { keys: u32, slots: u32, bins: u32, tiles: u32 }

@group(0) @binding(5) var<storage, read> bin_of_cell: array<u32>;
// The position of each key among the keys of its bin in its tile.
@group(0) @binding(6) var<storage, read_write> ranks: array<u32>;
@group(0) @binding(7) var<storage, read_write> key_bins: array<u32>;
// The number of keys of each bin in each tile, bin after bin.
@group(0) @binding(8) var<storage, read_write> matrix: array<u64>;
@group(0) @binding(9) var<storage, read_write> outside: array<atomic<u32>>;
@group(0) @binding(10) var<uniform> info: Info;
// The first tile of this dispatch.
@group(0) @binding(11) var<uniform> first_tile: vec4<u32>;

const WORKGROUP: u32 = 256u;
const ROUNDS: u32 = 8u;
var<workgroup> running: array<u32, 4096>;
var<workgroup> round_bins: array<u32, 256>;

@compute @workgroup_size(256)
fn main(
    @builtin(workgroup_id) group_id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let tile = first_tile.x + group_id.y * groups.x + group_id.x;
    for (var bin = local; bin < info.bins; bin += WORKGROUP) {
        running[bin] = 0u;
    }
    workgroupBarrier();
    for (var round = 0u; round < ROUNDS; round++) {
        let index = (tile * ROUNDS + round) * WORKGROUP + local;
        var bin = OUTSIDE;
        if (index < info.keys) {
            let cell = cell_of(keys[index], info.slots);
            if (cell == OUTSIDE) {
                atomicAdd(&outside[0], 1u);
            } else {
                bin = bin_of_cell[cell];
            }
        }
        round_bins[local] = bin;
        workgroupBarrier();
        // The keys of this round in the same bin: those before come first, and the last one moves the counter.
        var rank = 0u;
        var last = true;
        for (var other = 0u; other < WORKGROUP; other++) {
            if (round_bins[other] == bin) {
                if (other < local) {
                    rank++;
                } else if (other > local) {
                    last = false;
                }
            }
        }
        if (bin != OUTSIDE) {
            ranks[index] = running[bin] + rank;
            key_bins[index] = bin;
        }
        workgroupBarrier();
        if (bin != OUTSIDE && last) {
            running[bin] = running[bin] + rank + 1u;
        }
        workgroupBarrier();
    }
    if (tile < info.tiles) {
        for (var bin = local; bin < info.bins; bin += WORKGROUP) {
            matrix[bin * info.tiles + tile] = u64(running[bin]);
        }
    }
}
";

const PLACE_SHADER: &str = "
struct Info { keys: u32, slots: u32, bins: u32, tiles: u32 }

@group(0) @binding(0) var<storage, read> keys: array<u64>;
@group(0) @binding(1) var<storage, read> ranks: array<u32>;
@group(0) @binding(2) var<storage, read> key_bins: array<u32>;
// The first position of each tile in each bin, bin after bin.
@group(0) @binding(3) var<storage, read> starts: array<u64>;
@group(0) @binding(4) var<storage, read_write> output: array<u64>;
@group(0) @binding(5) var<uniform> info: Info;

const WORKGROUP: u32 = 256u;
const TILE: u32 = 2048u;
const OUTSIDE: u32 = 0xffffffffu;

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
    let bin = key_bins[index];
    if (bin == OUTSIDE) {
        return;
    }
    let start = u32(starts[bin * info.tiles + index / TILE]);
    output[start + ranks[index]] = keys[index];
}
";

/// The bin of each cell of `grid`, or [`GpuError::PartitionMismatch`] when `partition` does not group its cells.
fn cell_bins<K: SortKey>(grid: &BlockGrid<K>, partition: &Partition) -> Result<Vec<u32>, GpuError> {
    let bins = partition.bin_count();
    if bins > MAX_SCATTER_BINS {
        return Err(GpuError::TooManyBins {
            bins,
            max_bins: MAX_SCATTER_BINS,
        });
    }
    let mut table = Vec::with_capacity(grid.cell_count());
    for bin in 0..bins {
        let cells = partition.cells_of(bin).ok_or(GpuError::PartitionMismatch)?;
        // The bins are at most MAX_SCATTER_BINS, so they fit in u32.
        table.extend(cells.map(|_| bin as u32));
    }
    if table.len() != grid.cell_count() {
        return Err(GpuError::PartitionMismatch);
    }
    Ok(table)
}

/// The keys in the stable order of their bins, computed on the GPU. The bin of a key is the bin of `partition` that
/// holds its cell of `grid`.
///
/// The result equals the output of `ralps_core::scatter` with one chunk. A key outside the grid is
/// [`GpuError::KeyOutsideBounds`]. A partition that does not group the cells of `grid` is
/// [`GpuError::PartitionMismatch`], and more than [`MAX_SCATTER_BINS`] bins are [`GpuError::TooManyBins`].
pub fn device_scatter<K: SortKey>(
    gpu: &GpuDevice,
    grid: &BlockGrid<K>,
    partition: &Partition,
    keys: &[K],
) -> Result<Vec<K>, GpuError> {
    let flat = FlatGrid::of(grid)?;
    let table = cell_bins(grid, partition)?;
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    if flat.cells == 0 {
        return Err(GpuError::KeyOutsideBounds);
    }
    let too_large = GpuError::TooLarge {
        keys: keys.len(),
        max_keys: u32::MAX as usize,
    };
    let count = u32::try_from(keys.len()).map_err(|_| too_large)?;
    let place_shape = grid_shape(keys.len(), 256, &gpu.summary)?;
    let tiles = keys.len().div_ceil(SCATTER_TILE);
    let bins = partition.bin_count();
    let cells = bins * tiles;
    let scan = ScanPlan::new(gpu, cells)?;
    let ordered: Vec<u64> = keys.iter().map(|key| key.to_ordered()).collect();
    let info = [count, flat.firsts.len() as u32, bins as u32, tiles as u32];

    let mut rank_buffers = flat.search_buffers(gpu, &ordered);
    rank_buffers.extend([
        storage(gpu, "bin_of_cell", &u32_bytes(&table)),
        storage(gpu, "ranks", &u32_bytes(&vec![0; keys.len()])),
        storage(gpu, "key_bins", &u32_bytes(&vec![u32::MAX; keys.len()])),
        storage(gpu, "matrix", &u64_bytes(&vec![0; cells])),
        storage(gpu, "outside", &u32_bytes(&[0])),
        uniform(gpu, "info", &u32_bytes(&info)),
    ]);
    let mut batches = Vec::new();
    for first in (0..tiles).step_by(TILES_PER_DISPATCH) {
        let batch = (tiles - first).min(TILES_PER_DISPATCH);
        let shape = grid_shape(batch * SCATTER_TILE, SCATTER_TILE, &gpu.summary)?;
        // The tiles fit in u32, because the keys do.
        batches.push((
            uniform(gpu, "first_tile", &u32_bytes(&[first as u32])),
            shape,
        ));
    }
    let output = storage(gpu, "output", &u64_bytes(&vec![0; keys.len()]));
    let place_buffers = [
        &rank_buffers[0],
        &rank_buffers[6],
        &rank_buffers[7],
        &rank_buffers[8],
        &output,
        &rank_buffers[10],
    ];
    let outputs = run(gpu, |encoder| {
        let source = format!("{CELL_SEARCH}{RANK_SHADER}");
        for (first_tile, shape) in &batches {
            let bound: Vec<_> = rank_buffers.iter().chain([first_tile]).collect();
            dispatch(gpu, encoder, &source, &bound, *shape);
        }
        scan.record(gpu, encoder, &rank_buffers[8]);
        dispatch(gpu, encoder, PLACE_SHADER, &place_buffers, place_shape);
        vec![output.clone(), rank_buffers[9].clone()]
    })?;
    if words_u32(&outputs[1])[0] != 0 {
        return Err(GpuError::KeyOutsideBounds);
    }
    let mut sorted = words_u64(&outputs[0]);
    sorted.truncate(keys.len());
    Ok(sorted.into_iter().map(K::from_ordered).collect())
}
