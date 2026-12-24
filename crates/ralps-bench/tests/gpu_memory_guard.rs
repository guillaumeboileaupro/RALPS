//! The memory check of `gpu_baselines` (P09.7). No GPU is needed.

use ralps_bench::{available_bytes, gpu_run_fits, GPU_BYTES_PER_KEY, GPU_RESERVE_BYTES};

#[test]
fn the_available_memory_is_read_from_meminfo() {
    let meminfo =
        "MemTotal:       15994428 kB\nMemFree:          512000 kB\nMemAvailable:    4760444 kB\n";
    assert_eq!(available_bytes(meminfo), Some(4_760_444 * 1024));
    assert_eq!(available_bytes("MemTotal: 1 kB\n"), None);
    assert_eq!(available_bytes("MemAvailable: many kB\n"), None);
    assert_eq!(available_bytes("MemAvailable: 12\n"), None);
}

#[test]
fn a_run_must_leave_the_reserve() {
    let keys = 1_000_000;
    let need = keys as u64 * GPU_BYTES_PER_KEY + GPU_RESERVE_BYTES;
    assert!(gpu_run_fits(need, keys));
    assert!(!gpu_run_fits(need - 1, keys));
    assert!(gpu_run_fits(GPU_RESERVE_BYTES, 0));
    // About 2 GiB available, as before the OOM of P09.6: nothing runs.
    assert!(!gpu_run_fits(2 << 30, 1));
    assert!(!gpu_run_fits(u64::MAX - 1, usize::MAX));
}
