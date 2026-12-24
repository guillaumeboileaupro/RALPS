//! Exclusive prefix sums of u64 values, computed on the GPU (P09.4).
//!
//! Each workgroup scans 256 values in shared memory and writes their total to the next level, which is scanned the
//! same way until one workgroup holds every total. Each level then adds the scanned totals of the level above to its
//! values. All the levels are recorded on one command encoder, so the values are read back once.

use wgpu::{Buffer, CommandEncoder};

use crate::run::{dispatch, grid_shape, run, storage, u32_bytes, u64_bytes, uniform, words_u64};
use crate::{GpuDevice, GpuError};

/// Values per workgroup of the scan shaders.
pub const SCAN_WORKGROUP: usize = 256;

/// Scan the values of each workgroup in place, and write the total of workgroup `g` to `sums[g]`.
const SCAN_SHADER: &str = "
struct Info { items: u32, unused0: u32, unused1: u32, unused2: u32 }

@group(0) @binding(0) var<storage, read_write> values: array<u64>;
@group(0) @binding(1) var<storage, read_write> sums: array<u64>;
@group(0) @binding(2) var<uniform> info: Info;

const WORKGROUP: u32 = 256u;
var<workgroup> partial: array<u64, 256>;

@compute @workgroup_size(256)
fn main(
    @builtin(workgroup_id) group_id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let group = group_id.y * groups.x + group_id.x;
    let index = group * WORKGROUP + local;
    let inside = index < info.items;
    var value = u64(0u);
    if (inside) {
        value = values[index];
    }
    partial[local] = value;
    workgroupBarrier();
    // Inclusive sums by doubling strides: after the stride s, partial[i] holds the sum of the 2s values up to i.
    for (var stride = 1u; stride < WORKGROUP; stride = stride * 2u) {
        var before = u64(0u);
        if (local >= stride) {
            before = partial[local - stride];
        }
        workgroupBarrier();
        partial[local] = partial[local] + before;
        workgroupBarrier();
    }
    if (inside) {
        values[index] = partial[local] - value;
    }
    if (local == WORKGROUP - 1u) {
        sums[group] = partial[local];
    }
}
";

/// Add the scanned total of the workgroups before workgroup `g`, `sums[g]`, to each of its values.
const ADD_SHADER: &str = "
struct Info { items: u32, unused0: u32, unused1: u32, unused2: u32 }

@group(0) @binding(0) var<storage, read_write> values: array<u64>;
@group(0) @binding(1) var<storage, read> sums: array<u64>;
@group(0) @binding(2) var<uniform> info: Info;

const WORKGROUP: u32 = 256u;

@compute @workgroup_size(256)
fn main(
    @builtin(workgroup_id) group_id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let group = group_id.y * groups.x + group_id.x;
    let index = group * WORKGROUP + local;
    if (index < info.items) {
        values[index] = values[index] + sums[group];
    }
}
";

/// One level of a scan: the totals of its workgroups, its length and the shape of its dispatch.
struct Level {
    sums: Buffer,
    info: Buffer,
    shape: (u32, u32),
}

/// The buffers of a scan of `items` values held in a buffer of the caller.
pub(crate) struct ScanPlan {
    levels: Vec<Level>,
}

impl ScanPlan {
    /// Allocate the levels of a scan of `items` values.
    pub(crate) fn new(gpu: &GpuDevice, items: usize) -> Result<Self, GpuError> {
        let mut levels = Vec::new();
        let mut length = items;
        loop {
            let shape = grid_shape(length, SCAN_WORKGROUP, &gpu.summary)?;
            let too_large = GpuError::TooLarge {
                keys: length,
                max_keys: u32::MAX as usize,
            };
            let count = u32::try_from(length).map_err(|_| too_large)?;
            let groups = shape.0 as usize * shape.1 as usize;
            levels.push(Level {
                sums: storage(gpu, "sums", &u64_bytes(&vec![0; groups])),
                info: uniform(gpu, "info", &u32_bytes(&[count])),
                shape,
            });
            if groups == 1 {
                return Ok(Self { levels });
            }
            length = groups;
        }
    }

    /// Record the scan of `values` in place. `values` holds the number of values given to [`Self::new`].
    pub(crate) fn record(&self, gpu: &GpuDevice, encoder: &mut CommandEncoder, values: &Buffer) {
        let inputs: Vec<&Buffer> = std::iter::once(values)
            .chain(self.levels.iter().map(|level| &level.sums))
            .collect();
        for (level, input) in self.levels.iter().zip(&inputs) {
            let buffers = [*input, &level.sums, &level.info];
            dispatch(gpu, encoder, SCAN_SHADER, &buffers, level.shape);
        }
        // The top level has one workgroup, whose values are already final.
        for (level, input) in self.levels.iter().zip(&inputs).rev().skip(1) {
            let buffers = [*input, &level.sums, &level.info];
            dispatch(gpu, encoder, ADD_SHADER, &buffers, level.shape);
        }
    }
}

/// The exclusive prefix sums of `values`, computed on the GPU: value `i` of the result is the sum of the values
/// before `i`, modulo 2^64 as with `u64::wrapping_add`.
pub fn device_exclusive_scan(gpu: &GpuDevice, values: &[u64]) -> Result<Vec<u64>, GpuError> {
    if values.is_empty() {
        return Ok(Vec::new());
    }
    let plan = ScanPlan::new(gpu, values.len())?;
    let buffer = storage(gpu, "values", &u64_bytes(values));
    let outputs = run(gpu, |encoder| {
        plan.record(gpu, encoder, &buffer);
        vec![buffer.clone()]
    })?;
    let mut sums = words_u64(&outputs[0]);
    sums.truncate(values.len());
    Ok(sums)
}
