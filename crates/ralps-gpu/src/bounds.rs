//! Bounds of each region of a block, computed on the GPU (P09.3).
//!
//! The GPU reads the ordered encoding of the keys, a u64 whose order is the total order of the keys. Each region of a
//! key type is an interval of this encoding, so the region of a key is found by comparing its encoding with the first
//! encoding of each region. Each workgroup writes the smallest and largest key of each region, and the processor
//! merges these partial results into [`Bounds`].

use ralps_core::{Bounds, Region, SortKey};

use crate::run::{dispatch, grid_shape, run, storage, u32_bytes, u64_bytes, uniform, words_u64};
use crate::{GpuDevice, GpuError};

/// The regions that a key type can have, in ascending order, each with its first ordered encoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderedRegions {
    slots: Vec<(Region, u64)>,
}

impl OrderedRegions {
    /// Find where each region of `K` starts by binary search over the encodings of the key width. The region of an
    /// encoding never decreases when the encoding grows (`SortKey::region`).
    pub fn of<K: SortKey>() -> Self {
        let width = 8 * std::mem::size_of::<K>();
        let last = u64::MAX >> (64 - width);
        let region_at = |ordered: u64| K::from_ordered(ordered).region();
        let mut slots: Vec<(Region, u64)> = Vec::new();
        let mut start = 0;
        loop {
            let region = region_at(start);
            // Each region comes once and after the previous one, so the search ends after at most 7 regions.
            let ascends = slots.last().is_none_or(|&(previous, _)| previous < region);
            assert!(
                ascends,
                "the regions of the encodings must ascend: {region:?} after {slots:?}"
            );
            slots.push((region, start));
            if region_at(last) == region {
                return Self { slots };
            }
            // `low` is in the region and `high` is after it.
            let (mut low, mut high) = (start, last);
            while high - low > 1 {
                let middle = low + (high - low) / 2;
                if region_at(middle) == region {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            start = high;
        }
    }

    /// The regions with their first encoding, in ascending order.
    pub fn slots(&self) -> &[(Region, u64)] {
        &self.slots
    }

    /// The index of the region of an encoding in [`OrderedRegions::slots`].
    pub fn slot_of(&self, ordered: u64) -> usize {
        self.slots.partition_point(|&(_, first)| first <= ordered) - 1
    }

    pub(crate) fn firsts(&self) -> Vec<u64> {
        self.slots.iter().map(|&(_, first)| first).collect()
    }
}

/// Keys per workgroup of the bounds shader.
pub const BOUNDS_WORKGROUP: usize = 128;

const BOUNDS_SHADER: &str = "
struct Info { keys: u32, slots: u32, unused0: u32, unused1: u32 }

@group(0) @binding(0) var<storage, read> keys: array<u64>;
@group(0) @binding(1) var<storage, read> firsts: array<u64>;
@group(0) @binding(2) var<storage, read_write> partials: array<u64>;
@group(0) @binding(3) var<uniform> info: Info;

const WORKGROUP: u32 = 128u;
var<workgroup> lows: array<u64, 128>;
var<workgroup> highs: array<u64, 128>;

fn slot_of(key: u64) -> u32 {
    var slot = 0u;
    for (var index = 1u; index < info.slots; index++) {
        if (firsts[index] <= key) {
            slot = index;
        }
    }
    return slot;
}

@compute @workgroup_size(128)
fn main(
    @builtin(workgroup_id) group_id: vec3<u32>,
    @builtin(num_workgroups) groups: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let group = group_id.y * groups.x + group_id.x;
    let index = group * WORKGROUP + local;
    let inside = index < info.keys;
    var key = u64(0u);
    var slot = 0u;
    if (inside) {
        key = keys[index];
        slot = slot_of(key);
    }
    // An empty region keeps a low above its high.
    let none_low = ~u64(0u);
    let none_high = u64(0u);
    for (var region = 0u; region < info.slots; region++) {
        let mine = inside && slot == region;
        lows[local] = select(none_low, key, mine);
        highs[local] = select(none_high, key, mine);
        workgroupBarrier();
        for (var stride = WORKGROUP / 2u; stride > 0u; stride = stride / 2u) {
            if (local < stride) {
                lows[local] = min(lows[local], lows[local + stride]);
                highs[local] = max(highs[local], highs[local + stride]);
            }
            workgroupBarrier();
        }
        if (local == 0u) {
            let at = (group * info.slots + region) * 2u;
            partials[at] = lows[0];
            partials[at + 1u] = highs[0];
        }
        workgroupBarrier();
    }
}
";

/// The bounds of each region of `keys`, computed on the GPU. They equal [`Bounds::of`].
pub fn device_bounds<K: SortKey>(gpu: &GpuDevice, keys: &[K]) -> Result<Bounds<K>, GpuError> {
    if keys.is_empty() {
        return Ok(Bounds::EMPTY);
    }
    let regions = OrderedRegions::of::<K>();
    let slots = regions.slots().len();
    let shape = grid_shape(keys.len(), BOUNDS_WORKGROUP, &gpu.summary)?;
    let too_large = GpuError::TooLarge {
        keys: keys.len(),
        max_keys: u32::MAX as usize,
    };
    let count = u32::try_from(keys.len()).map_err(|_| too_large)?;
    let groups = shape.0 as usize * shape.1 as usize;
    let ordered: Vec<u64> = keys.iter().map(|key| key.to_ordered()).collect();

    let key_buffer = storage(gpu, "keys", &u64_bytes(&ordered));
    let first_buffer = storage(gpu, "firsts", &u64_bytes(&regions.firsts()));
    let partial_buffer = storage(gpu, "partials", &u64_bytes(&vec![0; groups * slots * 2]));
    let info = uniform(gpu, "info", &u32_bytes(&[count, slots as u32]));
    let outputs = run(gpu, |encoder| {
        let buffers = [&key_buffer, &first_buffer, &partial_buffer, &info];
        dispatch(gpu, encoder, BOUNDS_SHADER, &buffers, shape);
        vec![partial_buffer.clone()]
    })?;

    let partials = words_u64(&outputs[0]);
    let mut extremes = Vec::new();
    for slot in 0..slots {
        let pairs = partials.as_chunks::<2>().0.iter().skip(slot).step_by(slots);
        let (low, high) = pairs.fold((u64::MAX, 0), |(low, high), &[group_low, group_high]| {
            (low.min(group_low), high.max(group_high))
        });
        if low <= high {
            extremes.push(K::from_ordered(low));
            extremes.push(K::from_ordered(high));
        }
    }
    Ok(Bounds::of(&extremes))
}
