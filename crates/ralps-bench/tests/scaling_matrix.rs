//! The plan of `scaling_matrix` (P11.2): sizes that fit in memory and numbers of workers. No timing is checked.

use std::num::NonZeroUsize;

use ralps_bench::{
    host_bytes_needed, host_bytes_per_key_byte, host_run_fits, matrix_workers, speedup, NotRun,
    HOST_BYTES_PER_KEY_BYTE, HOST_BYTES_PER_KEY_BYTE_ONE_ARENA, HOST_RESERVE_BYTES,
};

fn workers(processors: usize) -> Vec<usize> {
    let processors = NonZeroUsize::new(processors).expect("positive");
    matrix_workers(processors)
        .into_iter()
        .map(NonZeroUsize::get)
        .collect()
}

#[test]
fn the_workers_stop_at_the_processors() {
    assert_eq!(workers(12), [1, 2, 4, 8, 12]);
    assert_eq!(workers(8), [1, 2, 4, 8]);
    assert_eq!(workers(9), [1, 2, 4, 8, 9]);
    assert_eq!(workers(3), [1, 2, 3]);
    assert_eq!(workers(2), [1, 2]);
    assert_eq!(workers(1), [1]);
    assert_eq!(workers(64), [1, 2, 4, 8, 64]);
}

const DEFAULT: u64 = HOST_BYTES_PER_KEY_BYTE;
const ONE_ARENA: u64 = HOST_BYTES_PER_KEY_BYTE_ONE_ARENA;

#[test]
fn a_size_runs_only_with_the_reserve_left() {
    let keys = 10_000_000;
    let needed = keys as u64 * 8 * DEFAULT + HOST_RESERVE_BYTES;
    assert_eq!(host_bytes_needed(keys, 8, DEFAULT), needed);
    assert_eq!(host_run_fits(Some(needed), keys, 8, DEFAULT), Ok(()));
    assert_eq!(
        host_run_fits(Some(needed - 1), keys, 8, DEFAULT),
        Err(NotRun::Memory {
            needed,
            available: needed - 1
        })
    );
    // Keys of 4 bytes need half of the memory of keys of 8 bytes.
    let half = keys as u64 * 4 * DEFAULT;
    assert_eq!(host_run_fits(Some(needed - half), keys, 4, DEFAULT), Ok(()));
    assert!(host_run_fits(Some(needed - half - 1), keys, 4, DEFAULT).is_err());
}

#[test]
fn one_arena_needs_less_memory() {
    assert_eq!(host_bytes_per_key_byte(None), DEFAULT);
    assert_eq!(host_bytes_per_key_byte(Some("1")), ONE_ARENA);
    assert_eq!(host_bytes_per_key_byte(Some(" 1\n")), ONE_ARENA);
    assert_eq!(host_bytes_per_key_byte(Some("2")), DEFAULT);
    assert_eq!(host_bytes_per_key_byte(Some("")), DEFAULT);
    assert_eq!(host_bytes_per_key_byte(Some("10")), DEFAULT);
    const { assert!(ONE_ARENA < DEFAULT) };
    // About 4 GiB available, as on the laptop of P11.2: 10,000,000 keys run with one arena only.
    let available = Some(4_200_000 * 1024);
    assert_eq!(host_run_fits(available, 10_000_000, 8, ONE_ARENA), Ok(()));
    assert!(matches!(
        host_run_fits(available, 10_000_000, 8, DEFAULT),
        Err(NotRun::Memory { .. })
    ));
    assert_eq!(host_run_fits(available, 1_000_000, 8, DEFAULT), Ok(()));
}

#[test]
fn the_boundaries_of_the_memory_check() {
    // An empty input needs nothing, even when the memory is unknown or zero.
    assert_eq!(host_run_fits(None, 0, 8, DEFAULT), Ok(()));
    assert_eq!(host_run_fits(Some(0), 0, 8, DEFAULT), Ok(()));
    assert_eq!(
        host_run_fits(None, 1, 8, DEFAULT),
        Err(NotRun::MemoryUnknown)
    );
    // Even one key keeps the reserve.
    assert!(host_run_fits(Some(HOST_RESERVE_BYTES), 1, 8, ONE_ARENA).is_err());
    assert_eq!(
        host_run_fits(Some(HOST_RESERVE_BYTES + 64), 1, 8, ONE_ARENA),
        Ok(())
    );
    let available = Some(4_200_000 * 1024);
    assert!(host_run_fits(available, 100_000_000, 8, ONE_ARENA).is_err());
    // The need saturates instead of wrapping to a small number.
    assert_eq!(host_bytes_needed(usize::MAX, usize::MAX, DEFAULT), u64::MAX);
    // 2^63 bytes of keys do not overflow, 32 times more do.
    assert_eq!(host_bytes_needed(1 << 60, 8, DEFAULT), u64::MAX);
    assert!(host_run_fits(Some(u64::MAX - 1), usize::MAX, 8, DEFAULT).is_err());
    assert_eq!(
        host_run_fits(Some(u64::MAX), usize::MAX, 8, DEFAULT),
        Ok(())
    );
}

#[test]
fn the_speedup_is_the_ratio_of_the_medians() {
    assert_eq!(speedup(30.0, 10.0), Some(3.0));
    assert_eq!(speedup(10.0, 40.0), Some(0.25));
    assert_eq!(speedup(10.0, 0.0), None);
    assert_eq!(speedup(f64::NAN, 1.0), None);
    assert_eq!(speedup(1.0, f64::INFINITY), None);
    assert_eq!(speedup(1.0, -1.0), None);
}
