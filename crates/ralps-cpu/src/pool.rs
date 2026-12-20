use std::error::Error;
use std::fmt;
use std::num::NonZeroUsize;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread;

use rayon::{ThreadPool, ThreadPoolBuildError, ThreadPoolBuilder};

/// Why a [`CpuPool`] could not be created.
#[derive(Debug)]
#[non_exhaustive]
pub enum PoolError {
    /// Rayon supports at most `limit` workers in one pool. It would silently use fewer workers.
    TooManyWorkers { workers: usize, limit: usize },
    /// The threads could not be started.
    Build(ThreadPoolBuildError),
}

impl fmt::Display for PoolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyWorkers { workers, limit } => {
                write!(f, "a pool has at most {limit} workers, got {workers}")
            }
            Self::Build(_) => f.write_str("the worker threads could not be started"),
        }
    }
}

impl Error for PoolError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::TooManyWorkers { .. } => None,
            Self::Build(error) => Some(error),
        }
    }
}

/// Worker threads for every parallel step of the CPU backend (R10).
///
/// All steps of a sort run in one pool. A nested call of [`CpuPool::run`] or of a Rayon function stays
/// on the same workers, so it adds no thread. Calls from several threads also share the workers.
///
/// The pool is separate from the global pool of Rayon. A program that also uses the global pool, or
/// that creates several pools, can have more busy threads than processors.
#[derive(Debug)]
pub struct CpuPool {
    workers: NonZeroUsize,
    threads: ThreadPool,
}

impl CpuPool {
    /// Start a pool with exactly `workers` threads. The environment variable `RAYON_NUM_THREADS` has no
    /// effect. The threads stop after the pool is dropped.
    pub fn new(workers: NonZeroUsize) -> Result<Self, PoolError> {
        Self::build(workers, ThreadPoolBuilder::new())
    }

    /// The pool of the process, with one worker per available processor, or one worker when their number
    /// is unknown. The first call starts it, and it is never stopped. After an error, the next call tries
    /// again.
    pub fn shared() -> Result<&'static Self, PoolError> {
        static POOL: OnceLock<CpuPool> = OnceLock::new();
        static START: Mutex<()> = Mutex::new(());

        if let Some(pool) = POOL.get() {
            return Ok(pool);
        }
        // Only one thread starts the pool, so concurrent first calls do not start extra threads.
        let _start = START.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(pool) = POOL.get() {
            return Ok(pool);
        }
        let workers = thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
        let pool = Self::new(workers)?;
        Ok(POOL.get_or_init(|| pool))
    }

    fn build(workers: NonZeroUsize, builder: ThreadPoolBuilder) -> Result<Self, PoolError> {
        let limit = rayon::max_num_threads();
        if workers.get() > limit {
            return Err(PoolError::TooManyWorkers {
                workers: workers.get(),
                limit,
            });
        }
        let threads = builder
            .num_threads(workers.get())
            .thread_name(|index| format!("ralps-cpu-{index}"))
            .build()
            .map_err(PoolError::Build)?;
        Ok(Self { workers, threads })
    }

    /// Number of worker threads. This is p in the target load and the score.
    pub fn workers(&self) -> NonZeroUsize {
        self.workers
    }

    /// Run `task` on a worker and wait for its result. Rayon functions called by `task` use this pool.
    ///
    /// A call from a worker of this pool runs `task` at once on the same thread. A panic of `task`
    /// continues in the caller, and the pool can still be used.
    pub fn run<R: Send>(&self, task: impl FnOnce() -> R + Send) -> R {
        self.threads.install(task)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads_that_cannot_start_are_an_error() {
        // No address space can hold this stack, so the first thread cannot start.
        let builder = ThreadPoolBuilder::new().stack_size(isize::MAX as usize / 2);
        let error = CpuPool::build(NonZeroUsize::MIN, builder).unwrap_err();
        assert!(matches!(error, PoolError::Build(_)), "{error:?}");
        assert!(error.source().is_some());
        assert_eq!(error.to_string(), "the worker threads could not be started");
    }
}
