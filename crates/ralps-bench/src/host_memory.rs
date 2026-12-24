//! The memory check before a measurement on the GPU (P09.7).
//!
//! On an integrated GPU the buffers of the device take main memory. A P09.6 test on 16,777,216 keys, started with
//! about 2 GiB available, ended with the OOM killer closing other programs, so a GPU measurement runs only when the
//! system keeps a reserve after its estimated need.

/// Memory left to the rest of the system during a GPU measurement.
pub const GPU_RESERVE_BYTES: u64 = 3 << 30;

/// Estimated memory of a GPU sort per key, host and device together. A P09.6 run of 1,000,003 keys peaked at 147 MiB
/// of resident memory, about 150 bytes per key, and its buffers on the device take about 50 more.
pub const GPU_BYTES_PER_KEY: u64 = 256;

/// The `MemAvailable` value of the text of `/proc/meminfo`, in bytes.
pub fn available_bytes(meminfo: &str) -> Option<u64> {
    let line = meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemAvailable:"))?;
    let kib: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    kib.checked_mul(1024)
}

/// Whether a GPU sort of `keys` keys leaves [`GPU_RESERVE_BYTES`] of `available` bytes.
pub fn gpu_run_fits(available: u64, keys: usize) -> bool {
    let need = (keys as u64)
        .saturating_mul(GPU_BYTES_PER_KEY)
        .saturating_add(GPU_RESERVE_BYTES);
    available >= need
}
