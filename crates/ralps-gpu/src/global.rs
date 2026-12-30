//! Sort of leaves above the leaf capacity in global memory (P13.4).
//!
//! A node slightly longer than a leaf of shared memory used to be split by a whole union grid, which costs three
//! submissions: its bounds, its counts and its scatter. With [`crate::DeviceSortOptions::global_leaf_keys`], such a
//! node is a global leaf instead, sorted in place in the buffer of the keys by a bitonic network, and every global
//! leaf is sorted in the submission that sorts the leaves of shared memory.
//!
//! The network compares every pair in ascending order: the first step of each merge compares a key with its mirror in
//! the block, the next steps with the key `stride` positions later. A leaf padded with the largest encoding up to a
//! power of two is sorted by it, and a comparison with a padding key never swaps, so the padding is skipped and needs
//! no memory. The keys are ordered encodings, so the result is the one of `ralps_core::reference_sort` bit for bit.

use std::ops::Range;

use wgpu::{Buffer, CommandEncoder, ComputePipeline};

use crate::run::{grid_shape, pipeline, record_dispatch, storage, u32_bytes, uniform};
use crate::{GpuDevice, GpuError};

/// Invocations per workgroup of the global network; each compares one pair.
pub const GLOBAL_WORKGROUP: usize = 256;

const GLOBAL_SHADER: &str = "
@group(0) @binding(0) var<storage, read_write> keys: array<u64>;
// For each leaf: its first key and its number of keys.
@group(0) @binding(1) var<storage, read> leaves: array<u32>;
// The number of leaves, the size of the merged blocks, the stride and the pairs of one leaf.
@group(0) @binding(2) var<uniform> step: vec4<u32>;

@compute @workgroup_size(256)
fn main(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
) {
    let item = id.y * groups.x * 256u + id.x;
    let leaf = item / step.w;
    if (leaf >= step.x) {
        return;
    }
    let pair = item % step.w;
    let stride = step.z;
    // The pair with a zero inserted at the bit of the stride: the lower key of the comparison.
    let below = pair & (stride - 1u);
    let index = ((pair - below) << 1u) | below;
    var partner = index | stride;
    if (stride * 2u == step.y) {
        // The first step of a merge compares a key of the lower half of its block with its mirror.
        partner = index ^ (step.y - 1u);
    }
    let start = leaves[leaf * 2u];
    let count = leaves[leaf * 2u + 1u];
    // The partner is above the index; a padding key is the largest and never moves.
    if (partner >= count) {
        return;
    }
    let low = keys[start + index];
    let high = keys[start + partner];
    if (low > high) {
        keys[start + index] = high;
        keys[start + partner] = low;
    }
}
";

/// The steps of the network for leaves of at most `size` keys, a power of two: (block, stride) from the blocks of 2
/// keys to the block of `size`, each from half the block down to 1.
pub fn network_steps(size: usize) -> Vec<(usize, usize)> {
    let mut steps = Vec::new();
    let mut block = 2;
    while block <= size {
        let mut stride = block / 2;
        while stride > 0 {
            steps.push((block, stride));
            stride /= 2;
        }
        block *= 2;
    }
    steps
}

/// The dispatches that sort the global leaves of a buffer of encodings, before they are recorded.
pub(crate) struct GlobalPlan {
    leaves: Buffer,
    steps: Vec<(Buffer, (u32, u32))>,
    pipeline: ComputePipeline,
}

impl GlobalPlan {
    /// Plan the sort of `leaves` in a buffer of `key_count` encodings. The leaves must not overlap and must be inside
    /// the buffer. `None` when no leaf has two keys.
    pub(crate) fn new(
        gpu: &GpuDevice,
        key_count: usize,
        leaves: &[Range<usize>],
    ) -> Result<Option<Self>, GpuError> {
        let leaves: Vec<&Range<usize>> = leaves.iter().filter(|leaf| leaf.len() > 1).collect();
        let Some(longest) = leaves.iter().map(|leaf| leaf.len()).max() else {
            return Ok(None);
        };
        let too_large = GpuError::TooLarge {
            keys: key_count,
            max_keys: u32::MAX as usize / 2,
        };
        // Positions, sizes and the pairs of all the leaves fit in u32.
        let size = longest
            .checked_next_power_of_two()
            .ok_or(too_large.clone())?;
        let pairs = (size / 2)
            .checked_mul(leaves.len())
            .filter(|&pairs| pairs <= u32::MAX as usize && size <= u32::MAX as usize / 2)
            .ok_or(too_large.clone())?;
        u32::try_from(key_count).map_err(|_| too_large)?;
        let shape = grid_shape(pairs, GLOBAL_WORKGROUP, &gpu.summary)?;
        let table: Vec<u32> = leaves
            .iter()
            .flat_map(|leaf| [leaf.start as u32, leaf.len() as u32])
            .collect();
        let steps = network_steps(size)
            .into_iter()
            .map(|(block, stride)| {
                let info = [
                    leaves.len() as u32,
                    block as u32,
                    stride as u32,
                    (size / 2) as u32,
                ];
                (uniform(gpu, "step", &u32_bytes(&info)), shape)
            })
            .collect();
        Ok(Some(Self {
            leaves: storage(gpu, "global leaves", &u32_bytes(&table)),
            steps,
            pipeline: pipeline(gpu, GLOBAL_SHADER),
        }))
    }

    /// Record the sort of the global leaves of `keys`, a buffer of ordered encodings.
    pub(crate) fn record(&self, gpu: &GpuDevice, encoder: &mut CommandEncoder, keys: &Buffer) {
        for (step, shape) in &self.steps {
            record_dispatch(
                gpu,
                encoder,
                &self.pipeline,
                &[keys, &self.leaves, step],
                *shape,
            );
        }
    }
}
