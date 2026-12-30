//! Checks the memory passes that `cache_profile` times (P08.5). No time is checked.

use std::num::NonZeroUsize;

use ralps_bench::{time_memory_passes, uniform, MemoryPasses};
use ralps_core::{BlockSettings, CostModel, MemoryBudget, SortParameters};
use ralps_cpu::CpuPool;

fn settings(chunk_keys: usize) -> BlockSettings {
    let parameters = SortParameters {
        grid_intervals: 64,
        small_node_keys: 64,
        chunk_keys,
        max_depth: 4,
    };
    BlockSettings {
        config: parameters.validate().unwrap(),
        model: CostModel::default(),
        overdecomposition: NonZeroUsize::MIN,
        tolerance_percent: 10,
        fallback: None,
        budget: MemoryBudget::Unlimited,
        detect_presorted: false,
        standard_max_keys: 0,
        sampled_splitters: false,
    }
}

#[test]
fn every_pass_runs_for_any_number_of_threads() {
    let keys: Vec<u64> = uniform(0, u64::MAX, 50_003, 5).unwrap();
    for workers in [1, 2, 3, 8] {
        let pool = CpuPool::new(NonZeroUsize::new(workers).unwrap()).unwrap();
        // Several chunks, and more threads than chunks.
        for chunk_keys in [4_096, 50_003] {
            let passes = time_memory_passes(&pool, &keys, &settings(chunk_keys)).unwrap();
            let times = [
                passes.read_ns,
                passes.copy_ns,
                passes.count_ns,
                passes.scatter_ns,
            ];
            assert!(times.iter().all(|&time| time > 0), "{workers} {passes:?}");
        }
    }
}

#[test]
fn small_and_constant_blocks_are_measured() {
    let pool = CpuPool::new(NonZeroUsize::new(4).unwrap()).unwrap();
    // Fewer keys than threads, and one key value: the grid then has one cell.
    for keys in [vec![9_u64, 1, 5], vec![7; 1_000], vec![]] {
        let passes = time_memory_passes(&pool, &keys, &settings(4_096));
        assert!(passes.is_ok(), "{keys:?}");
    }
    assert_eq!(MemoryPasses::default().scatter_ns, 0);
}
