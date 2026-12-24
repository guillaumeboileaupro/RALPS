//! Sort of the leaves of a block, computed on the GPU (P09.5).
//!
//! One workgroup sorts one leaf in shared memory with a bitonic network, on the ordered encodings of the keys. The
//! leaf is padded with the largest encoding up to a power of two, so the padding sorts after every key and the first
//! keys of the network are the sorted leaf. The ordered encoding is a bijection of the bits, so the result is the
//! one of `ralps_core::reference_sort` bit for bit, NaN payloads and signs of zero included.

use std::ops::Range;

use ralps_core::SortKey;
use wgpu::{Buffer, CommandEncoder};

use crate::run::{dispatch, grid_shape, run, storage, u32_bytes, u64_bytes, uniform, words_u64};
use crate::{AdapterSummary, GpuDevice, GpuError};

/// Invocations per workgroup of the leaf sort.
pub const LEAF_WORKGROUP: usize = 256;

/// Most leaves sorted by one dispatch, to stay well below the preemption timeout of a GPU that drives a display.
pub const LEAVES_PER_DISPATCH: usize = 512;

/// `SLOTS` is replaced by the number of keys held in shared memory, a power of two.
const LEAF_SHADER: &str = "
@group(0) @binding(0) var<storage, read_write> keys: array<u64>;
// For each leaf: its first key and its number of keys.
@group(0) @binding(1) var<storage, read> leaves: array<u32>;
// The number of leaves, then the first leaf of this dispatch.
@group(0) @binding(2) var<uniform> info: vec4<u32>;

const WORKGROUP: u32 = 256u;
const CAPACITY: u32 = SLOTSu;
var<workgroup> network: array<u64, CAPACITY>;
var<workgroup> length: u32;

@compute @workgroup_size(256)
fn main(
    @builtin(workgroup_id) group_id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let leaf = info.y + group_id.y * groups.x + group_id.x;
    var start = 0u;
    if (local == 0u) {
        var count = 0u;
        if (leaf < info.x) {
            count = leaves[leaf * 2u + 1u];
        }
        length = count;
    }
    if (leaf < info.x) {
        start = leaves[leaf * 2u];
    }
    // The same value in every invocation, so the loops below reach their barriers together.
    let count = workgroupUniformLoad(&length);
    var size = 1u;
    while (size < count) {
        size = size * 2u;
    }
    for (var index = local; index < size; index += WORKGROUP) {
        if (index < count) {
            network[index] = keys[start + index];
        } else {
            network[index] = ~u64(0u);
        }
    }
    workgroupBarrier();
    for (var block = 2u; block <= size; block = block * 2u) {
        for (var stride = block / 2u; stride > 0u; stride = stride / 2u) {
            for (var index = local; index < size; index += WORKGROUP) {
                let partner = index ^ stride;
                if (partner > index) {
                    let low = network[index];
                    let high = network[partner];
                    let ascending = (index & block) == 0u;
                    if ((low > high) == ascending) {
                        network[index] = high;
                        network[partner] = low;
                    }
                }
            }
            workgroupBarrier();
        }
    }
    for (var index = local; index < count; index += WORKGROUP) {
        keys[start + index] = network[index];
    }
}
";

/// The most keys of one leaf on `adapter`: the largest power of two whose encodings fit in its shared memory.
pub fn leaf_capacity(adapter: &AdapterSummary) -> usize {
    let words = (adapter.max_compute_workgroup_storage_size as usize / 8).saturating_sub(1);
    // One u32 of shared memory holds the length, so the network takes less than all of it.
    if words == 0 {
        0
    } else {
        1 << words.ilog2()
    }
}

/// The checks of [`device_sort_leaves`] before any GPU work: the leaves in ascending order, without overlap, inside
/// `keys`, and none longer than `capacity`.
pub fn check_leaves(
    key_count: usize,
    leaves: &[Range<usize>],
    capacity: usize,
) -> Result<(), GpuError> {
    let mut end = 0;
    for leaf in leaves {
        if leaf.start < end || leaf.start > leaf.end || leaf.end > key_count {
            return Err(GpuError::InvalidLeaves);
        }
        if leaf.len() > capacity {
            return Err(GpuError::LeafTooLarge {
                keys: leaf.len(),
                max_keys: capacity,
            });
        }
        end = leaf.end;
    }
    Ok(())
}

/// The dispatches that sort the leaves of a buffer of encodings, before they are recorded.
pub(crate) struct LeafPlan {
    leaves: Buffer,
    batches: Vec<(Buffer, (u32, u32))>,
    source: String,
}

impl LeafPlan {
    /// Plan the sort of `leaves`, already checked by [`check_leaves`], in a buffer of `key_count` encodings. `None`
    /// when no leaf has two keys.
    pub(crate) fn new(
        gpu: &GpuDevice,
        key_count: usize,
        leaves: &[Range<usize>],
    ) -> Result<Option<Self>, GpuError> {
        let leaves: Vec<&Range<usize>> = leaves.iter().filter(|leaf| leaf.len() > 1).collect();
        if leaves.is_empty() {
            return Ok(None);
        }
        // The keys fit in one binding, so their positions fit in u32.
        grid_shape(key_count, LEAF_WORKGROUP, &gpu.summary)?;
        let too_large = GpuError::TooLarge {
            keys: key_count,
            max_keys: u32::MAX as usize,
        };
        u32::try_from(key_count).map_err(|_| too_large)?;
        let table: Vec<u32> = leaves
            .iter()
            .flat_map(|leaf| [leaf.start as u32, leaf.len() as u32])
            .collect();
        let mut batches = Vec::new();
        for first in (0..leaves.len()).step_by(LEAVES_PER_DISPATCH) {
            let batch = (leaves.len() - first).min(LEAVES_PER_DISPATCH);
            let shape = grid_shape(batch, 1, &gpu.summary)?;
            // The leaves are at most the keys, so they fit in u32.
            let info = [leaves.len() as u32, first as u32];
            batches.push((uniform(gpu, "info", &u32_bytes(&info)), shape));
        }
        let capacity = leaf_capacity(&gpu.summary);
        Ok(Some(Self {
            leaves: storage(gpu, "leaves", &u32_bytes(&table)),
            batches,
            source: LEAF_SHADER.replace("SLOTS", &capacity.to_string()),
        }))
    }

    /// Record the sort of the leaves of `keys`, a buffer of ordered encodings.
    pub(crate) fn record(&self, gpu: &GpuDevice, encoder: &mut CommandEncoder, keys: &Buffer) {
        for (info, shape) in &self.batches {
            dispatch(
                gpu,
                encoder,
                &self.source,
                &[keys, &self.leaves, info],
                *shape,
            );
        }
    }
}

/// Sort each leaf of `keys` in the order of `SortKey::total_order`, on the GPU. The keys outside the leaves do not
/// change.
///
/// The leaves must be in ascending order, must not overlap and must be inside `keys`; otherwise the result is
/// [`GpuError::InvalidLeaves`]. A leaf longer than [`leaf_capacity`] is [`GpuError::LeafTooLarge`]. After an error,
/// `keys` is unchanged.
pub fn device_sort_leaves<K: SortKey>(
    gpu: &GpuDevice,
    keys: &mut [K],
    leaves: &[Range<usize>],
) -> Result<(), GpuError> {
    check_leaves(keys.len(), leaves, leaf_capacity(&gpu.summary))?;
    let Some(plan) = LeafPlan::new(gpu, keys.len(), leaves)? else {
        return Ok(());
    };
    let ordered: Vec<u64> = keys.iter().map(|key| key.to_ordered()).collect();
    let key_buffer = storage(gpu, "keys", &u64_bytes(&ordered));
    let outputs = run(gpu, |encoder| {
        plan.record(gpu, encoder, &key_buffer);
        vec![key_buffer.clone()]
    })?;
    let sorted = words_u64(&outputs[0]);
    for (key, &encoding) in keys.iter_mut().zip(&sorted) {
        *key = K::from_ordered(encoding);
    }
    Ok(())
}
