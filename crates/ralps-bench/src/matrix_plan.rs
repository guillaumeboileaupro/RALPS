//! The plan of the distribution and scaling matrix (P11.2): which sizes and numbers of workers run.
//!
//! A size runs only when the system keeps [`HOST_RESERVE_BYTES`] after the estimated need of [`measure`], so that
//! a large size never pushes the machine into the OOM killer. The sizes that do not fit are kept in the plan with
//! the reason, so that the raw results say what did not run.
//!
//! [`measure`]: crate::measure

use std::num::NonZeroUsize;

/// Memory left to the rest of the system during a measurement, as for the GPU (P09.7).
pub const HOST_RESERVE_BYTES: u64 = 3 << 30;

/// Estimated bytes of [`measure`](crate::measure) per byte of key with the default allocator of glibc. Its arenas
/// per thread keep the buffers that the workers free: 1,000,000 and 2,000,000 u64 keys peaked at 254 MB and 436 MB
/// of resident memory, about 24 bytes per byte of key, so the estimate keeps a third more.
pub const HOST_BYTES_PER_KEY_BYTE: u64 = 32;

/// Estimated bytes per byte of key with one arena (`MALLOC_ARENA_MAX=1`): the input, the reference output, the
/// work buffer and the buffers of the recursion. The same runs peaked at 38 MB and 69 MB, about 4 bytes per byte of
/// key, so the estimate keeps twice that.
pub const HOST_BYTES_PER_KEY_BYTE_ONE_ARENA: u64 = 8;

/// Why a size of the plan does not run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotRun {
    /// `needed` bytes, the reserve included, are more than the `available` bytes.
    Memory { needed: u64, available: u64 },
    /// The available memory cannot be read, so no size above zero runs.
    MemoryUnknown,
}

/// The estimate per byte of key for the value of the variable `MALLOC_ARENA_MAX`: one arena when it is `1`.
pub fn host_bytes_per_key_byte(malloc_arena_max: Option<&str>) -> u64 {
    if malloc_arena_max.map(str::trim) == Some("1") {
        HOST_BYTES_PER_KEY_BYTE_ONE_ARENA
    } else {
        HOST_BYTES_PER_KEY_BYTE
    }
}

/// Bytes that a measurement of `keys` keys of `key_bytes` bytes needs at `per_key_byte` bytes per byte of key, the
/// reserve included. Saturates.
pub fn host_bytes_needed(keys: usize, key_bytes: usize, per_key_byte: u64) -> u64 {
    (keys as u64)
        .saturating_mul(key_bytes as u64)
        .saturating_mul(per_key_byte)
        .saturating_add(HOST_RESERVE_BYTES)
}

/// Whether a measurement of `keys` keys of `key_bytes` bytes runs with `available` bytes (`None` when unknown), at
/// `per_key_byte` bytes per byte of key. An empty input always runs.
pub fn host_run_fits(
    available: Option<u64>,
    keys: usize,
    key_bytes: usize,
    per_key_byte: u64,
) -> Result<(), NotRun> {
    if keys == 0 {
        return Ok(());
    }
    let available = available.ok_or(NotRun::MemoryUnknown)?;
    let needed = host_bytes_needed(keys, key_bytes, per_key_byte);
    if available >= needed {
        Ok(())
    } else {
        Err(NotRun::Memory { needed, available })
    }
}

/// The numbers of workers of the matrix before the limit of the machine: one worker, powers of two, then all the
/// logical processors.
pub const MATRIX_WORKERS: [usize; 4] = [1, 2, 4, 8];

/// The numbers of workers of the matrix on `processors` logical processors: [`MATRIX_WORKERS`] up to
/// `processors`, then `processors`, ascending and without repetition.
pub fn matrix_workers(processors: NonZeroUsize) -> Vec<NonZeroUsize> {
    let mut workers: Vec<NonZeroUsize> = MATRIX_WORKERS
        .into_iter()
        .filter(|&count| count < processors.get())
        .filter_map(NonZeroUsize::new)
        .collect();
    workers.push(processors);
    workers
}

/// The speedup of a median time over a baseline median: `baseline / median`. `None` when a time is not finite or
/// the median is not positive.
pub fn speedup(baseline: f64, median: f64) -> Option<f64> {
    (baseline.is_finite() && median.is_finite() && median > 0.0).then(|| baseline / median)
}
