//! Device memory of the GPU sort, planned before it runs (P10.3).
//!
//! An integrated GPU has no VRAM of its own: its buffers, and the staging copies that `Queue::write_buffer` makes of
//! them, take main memory. [`DeviceMemoryPlan`] bounds, before anything is allocated, the bytes that one
//! [`crate::device_sort`] of `keys` keys allocates on the device at once, and the largest buffer it asks for.
//!
//! Each pass allocates its buffers, runs once and frees them, so the bound is the largest pass. For each buffer
//! that a pass writes, the model counts the buffer, its staging copy and [`ALLOCATION_SLACK`] bytes of alignment;
//! for each buffer read back, the readback buffer and the slack. Every buffer has at least 16 bytes. The node of a
//! pass has at most every key, at most `max(max_union_cells, 2^FALLBACK_DIGIT_BITS + 1)` cells, and at most
//! [`MAX_SCATTER_BINS`] bins; a leaf has at least two keys. The leaves pass also holds the global leaves of
//! [`crate::DeviceSortOptions`].

use ralps_core::{max_union_cells, Region, SortConfig};

use crate::{
    grid_shape, AdapterSummary, GpuError, BOUNDS_WORKGROUP, FALLBACK_DIGIT_BITS,
    LEAVES_PER_DISPATCH, MAX_SCATTER_BINS, SCAN_WORKGROUP, SCATTER_TILE, TILES_PER_DISPATCH,
};

/// Bytes the allocator may add to one buffer for alignment. The Intel UHD Graphics and llvmpipe added at most 64.
pub const ALLOCATION_SLACK: u64 = 128;

/// Bytes of the smallest buffer of a pass.
const MIN_BUFFER: u64 = 16;

/// An upper bound on the device memory of one `device_sort`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceMemoryPlan {
    keys: usize,
    device_bytes: u64,
    largest_buffer_bytes: u64,
}

/// Bytes of the passes, added with overflow checks.
#[derive(Default)]
struct Pass {
    bytes: u64,
    largest: u64,
}

impl Pass {
    /// A buffer of `bytes` bytes, written from the processor.
    fn written(&mut self, bytes: u64) -> Option<()> {
        let bytes = bytes.max(MIN_BUFFER);
        self.largest = self.largest.max(bytes);
        self.bytes = self
            .bytes
            .checked_add(bytes.checked_mul(2)?.checked_add(ALLOCATION_SLACK)?)?;
        Some(())
    }

    /// `count` buffers of `bytes` bytes, written from the processor.
    fn written_times(&mut self, count: u64, bytes: u64) -> Option<()> {
        let bytes = bytes.max(MIN_BUFFER);
        self.largest = self.largest.max(bytes);
        let each = bytes.checked_mul(2)?.checked_add(ALLOCATION_SLACK)?;
        self.bytes = self.bytes.checked_add(each.checked_mul(count)?)?;
        Some(())
    }

    /// A buffer of `bytes` bytes, copied into a readback buffer.
    fn read_back(&mut self, bytes: u64) -> Option<()> {
        let bytes = bytes.max(MIN_BUFFER);
        self.bytes = self
            .bytes
            .checked_add(bytes.checked_add(ALLOCATION_SLACK)?)?;
        Some(())
    }
}

/// The workgroups of a dispatch, as `grid_shape` gives them.
fn groups(items: usize, workgroup: usize, adapter: &AdapterSummary) -> Result<u64, GpuError> {
    let (x, y) = grid_shape(items, workgroup, adapter)?;
    Ok(u64::from(x) * u64::from(y))
}

impl DeviceMemoryPlan {
    /// Plan the sort of `keys` keys with the grids of `config` on `adapter`.
    ///
    /// [`GpuError::TooLarge`] when a buffer or a dispatch of the bound does not fit in the limits of the adapter: the
    /// keys themselves, the counts of every bin in every tile of a node of every key, or the boundaries of the grid.
    pub fn new(
        keys: usize,
        config: &SortConfig,
        adapter: &AdapterSummary,
    ) -> Result<Self, GpuError> {
        let limit = adapter
            .max_storage_buffer_binding_size
            .min(adapter.max_buffer_size);
        let too_large = || GpuError::TooLarge {
            keys,
            max_keys: usize::try_from(limit / 8).unwrap_or(usize::MAX),
        };
        let cells = max_union_cells(config)
            .ok_or_else(too_large)?
            .max((1 << FALLBACK_DIGIT_BITS) + 1);
        let bins = cells.min(MAX_SCATTER_BINS);
        let tiles = keys.div_ceil(SCATTER_TILE);
        let counts = bins.checked_mul(tiles).ok_or_else(too_large)?;
        // The checks of `device_sort` and of its scatter, before any buffer.
        grid_shape(keys, SCATTER_TILE, adapter)?;
        grid_shape(counts, SCAN_WORKGROUP, adapter)?;
        let partials = groups(keys, BOUNDS_WORKGROUP, adapter)?;
        // The levels of the scan of the counts, as `ScanPlan::new` makes them.
        let mut levels = Vec::new();
        let mut length = counts;
        loop {
            let level = groups(length, SCAN_WORKGROUP, adapter)?;
            levels.push(level);
            if level == 1 {
                break;
            }
            length = level as usize;
        }
        let passes = [
            Self::bounds(keys as u64, partials),
            Self::histogram(keys as u64, cells as u64),
            Self::scatter(
                keys as u64,
                cells as u64,
                bins as u64,
                tiles as u64,
                &levels,
            ),
            Self::leaves(keys as u64),
        ];
        let mut plan = Self {
            keys,
            device_bytes: 0,
            largest_buffer_bytes: 0,
        };
        for pass in passes {
            let pass = pass.ok_or_else(too_large)?;
            plan.device_bytes = plan.device_bytes.max(pass.bytes);
            plan.largest_buffer_bytes = plan.largest_buffer_bytes.max(pass.largest);
        }
        // The boundaries of a grid of many intervals can exceed one binding even when the keys and the counts fit.
        if plan.largest_buffer_bytes > limit {
            return Err(too_large());
        }
        Ok(plan)
    }

    /// The keys and the grid of a cell search: bindings 0 to 4 of `CELL_SEARCH`.
    fn search(pass: &mut Pass, keys: u64, cells: u64) -> Option<()> {
        let slots = Region::ALL.len() as u64;
        pass.written(keys.checked_mul(8)?)?;
        pass.written(8 * slots)?;
        pass.written(16 * slots)?;
        pass.written(16 * slots)?;
        pass.written(cells.checked_mul(8)?)
    }

    fn bounds(keys: u64, partials: u64) -> Option<Pass> {
        let slots = Region::ALL.len() as u64;
        let mut pass = Pass::default();
        let partial_bytes = partials.checked_mul(16 * slots)?;
        pass.written(keys.checked_mul(8)?)?;
        pass.written(8 * slots)?;
        pass.written(partial_bytes)?;
        pass.written(MIN_BUFFER)?;
        pass.read_back(partial_bytes)?;
        Some(pass)
    }

    fn histogram(keys: u64, cells: u64) -> Option<Pass> {
        let mut pass = Pass::default();
        Self::search(&mut pass, keys, cells)?;
        let counts = cells.checked_mul(4)?;
        pass.written(counts)?;
        pass.written(MIN_BUFFER)?;
        pass.written(MIN_BUFFER)?;
        pass.read_back(counts)?;
        pass.read_back(MIN_BUFFER)?;
        Some(pass)
    }

    fn scatter(keys: u64, cells: u64, bins: u64, tiles: u64, levels: &[u64]) -> Option<Pass> {
        let mut pass = Pass::default();
        Self::search(&mut pass, keys, cells)?;
        pass.written(cells.checked_mul(4)?)?;
        pass.written(keys.checked_mul(4)?)?;
        pass.written(keys.checked_mul(4)?)?;
        pass.written(bins.checked_mul(tiles)?.checked_mul(8)?)?;
        pass.written(MIN_BUFFER)?;
        pass.written(MIN_BUFFER)?;
        pass.written_times(tiles.div_ceil(TILES_PER_DISPATCH as u64), MIN_BUFFER)?;
        pass.written(keys.checked_mul(8)?)?;
        for &level in levels {
            pass.written(level.checked_mul(8)?)?;
            pass.written(MIN_BUFFER)?;
        }
        pass.read_back(keys.checked_mul(8)?)?;
        pass.read_back(MIN_BUFFER)?;
        Some(pass)
    }

    fn leaves(keys: u64) -> Option<Pass> {
        let mut pass = Pass::default();
        let leaves = keys / 2;
        pass.written_times(leaves.div_ceil(LEAVES_PER_DISPATCH as u64), MIN_BUFFER)?;
        pass.written(leaves.checked_mul(8)?)?;
        // The global leaves of P13.4: their own table, whose entries and those of the table above are at most one
        // per two keys, and one uniform per step of a network of at most the keys rounded up to a power of two.
        let bits = u64::from(u64::BITS - keys.saturating_sub(1).leading_zeros());
        pass.written(MIN_BUFFER)?;
        pass.written_times(bits * (bits + 1) / 2, MIN_BUFFER)?;
        pass.written(keys.checked_mul(8)?)?;
        pass.read_back(keys.checked_mul(8)?)?;
        Some(pass)
    }

    /// Keys of the planned sort.
    pub fn keys(&self) -> usize {
        self.keys
    }

    /// At most this many bytes are allocated on the device at once by the sort, on top of what was allocated before.
    pub fn device_bytes(&self) -> u64 {
        self.device_bytes
    }

    /// The largest buffer of the sort, within the storage binding and buffer limits of the adapter.
    pub fn largest_buffer_bytes(&self) -> u64 {
        self.largest_buffer_bytes
    }

    /// [`GpuError::OutOfMemory`] when the device bytes of the plan exceed `available` bytes.
    pub fn check(&self, available: u64) -> Result<(), GpuError> {
        if self.device_bytes > available {
            return Err(GpuError::OutOfMemory {
                needed: self.device_bytes,
                available,
            });
        }
        Ok(())
    }
}
