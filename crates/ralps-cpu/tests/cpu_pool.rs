//! Checks the pool of worker threads (ARCHITECTURE.md, Concurrency, R10).

use std::collections::HashSet;
use std::env;
use std::error::Error;
use std::num::NonZeroUsize;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Barrier, Mutex};
use std::thread::{self, ThreadId};

use ralps_cpu::{CpuPool, PoolError};
use rayon::prelude::*;

fn pool(workers: usize) -> CpuPool {
    CpuPool::new(NonZeroUsize::new(workers).unwrap()).unwrap()
}

/// Threads of the pool. The barrier opens only when `workers` threads run at the same time.
fn worker_threads(pool: &CpuPool) -> HashSet<ThreadId> {
    // With another number of threads, the barrier would block forever.
    assert_eq!(pool.run(rayon::current_num_threads), pool.workers().get());
    let barrier = Barrier::new(pool.workers().get());
    let threads = pool.run(|| {
        rayon::broadcast(|_| {
            barrier.wait();
            thread::current().id()
        })
    });
    threads.into_iter().collect()
}

#[test]
fn a_pool_has_exactly_the_requested_workers() {
    for workers in [1, 2, 5] {
        let pool = pool(workers);
        assert_eq!(pool.workers().get(), workers);
        assert_eq!(pool.run(rayon::current_num_threads), workers);
        let threads = worker_threads(&pool);
        assert_eq!(threads.len(), workers);
        assert!(!threads.contains(&thread::current().id()));
        let name = pool.run(|| thread::current().name().map(String::from));
        assert!(name.unwrap().starts_with("ralps-cpu-"));
    }
}

#[test]
fn the_environment_does_not_change_the_number_of_workers() {
    // Run the previous test in a new process, because Rayon reads the variable of its process.
    let status = Command::new(env::current_exe().unwrap())
        .args(["--exact", "a_pool_has_exactly_the_requested_workers"])
        .env("RAYON_NUM_THREADS", "3")
        .output()
        .unwrap();
    let output = String::from_utf8_lossy(&status.stdout);
    assert!(status.status.success(), "{output}");
    assert!(output.contains("1 passed"), "{output}");
}

#[test]
fn too_many_workers_are_rejected() {
    let limit = rayon::max_num_threads();
    for workers in [limit + 1, usize::MAX] {
        let error = CpuPool::new(NonZeroUsize::new(workers).unwrap()).unwrap_err();
        let PoolError::TooManyWorkers {
            workers: got,
            limit: most,
        } = error
        else {
            panic!("{error:?}");
        };
        assert_eq!((got, most), (workers, limit));
        assert!(error.source().is_none());
        let message = format!("a pool has at most {limit} workers, got {workers}");
        assert_eq!(error.to_string(), message);
    }
}

#[test]
fn nested_calls_stay_on_the_same_workers() {
    let pool = pool(3);
    let workers = worker_threads(&pool);
    pool.run(|| {
        let outer = thread::current().id();
        assert_eq!(pool.run(|| thread::current().id()), outer);
    });
    // Parallel work inside parallel work, with a nested call at each level.
    let seen = Mutex::new(HashSet::new());
    let sum: u64 = pool.run(|| {
        (0..64_u64)
            .into_par_iter()
            .map(|row| {
                let cells = pool.run(|| {
                    (0..64_u64)
                        .into_par_iter()
                        .map(|cell| {
                            seen.lock().unwrap().insert(thread::current().id());
                            row * 64 + cell
                        })
                        .sum::<u64>()
                });
                seen.lock().unwrap().insert(thread::current().id());
                cells
            })
            .sum()
    });
    assert_eq!(sum, 4_095 * 4_096 / 2);
    assert!(seen.into_inner().unwrap().is_subset(&workers));
}

#[test]
fn concurrent_callers_share_the_workers() {
    let pool = pool(2);
    let workers = worker_threads(&pool);
    let (busy, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
    thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| {
                for _ in 0..50 {
                    let id = pool.run(|| {
                        let now = busy.fetch_add(1, Ordering::SeqCst) + 1;
                        most.fetch_max(now, Ordering::SeqCst);
                        thread::yield_now();
                        busy.fetch_sub(1, Ordering::SeqCst);
                        thread::current().id()
                    });
                    assert!(workers.contains(&id));
                }
            });
        }
    });
    assert!(most.into_inner() <= 2);
}

#[test]
fn a_panic_reaches_the_caller_and_the_pool_survives() {
    let pool = pool(2);
    let workers = worker_threads(&pool);
    let result = catch_unwind(AssertUnwindSafe(|| {
        pool.run(|| {
            (0..100).into_par_iter().for_each(|index| {
                assert_ne!(index, 42, "expected panic of the test");
            })
        })
    }));
    assert!(result.is_err());
    assert_eq!(worker_threads(&pool), workers);
}

#[test]
fn the_shared_pool_is_started_once() {
    let barrier = Barrier::new(8);
    let pools: Vec<&CpuPool> = thread::scope(|scope| {
        let calls: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    barrier.wait();
                    CpuPool::shared().unwrap()
                })
            })
            .collect();
        calls.into_iter().map(|call| call.join().unwrap()).collect()
    });
    assert!(pools.iter().all(|pool| std::ptr::eq(*pool, pools[0])));
    let expected = thread::available_parallelism().unwrap();
    assert_eq!(pools[0].workers(), expected);
    assert_eq!(worker_threads(pools[0]).len(), expected.get());
}
