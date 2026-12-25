//! Routing and fallback of P10.4, on adapters described by hand and with fake GPU sorts: no GPU is needed.

use std::cell::Cell;

use ralps_core::{reference_sort, SortConfig, SortKey, SortParameters};
use ralps_gpu::{
    choose_route, hybrid_sort, sort_routed, AdapterKind, AdapterSummary, CpuReason,
    DeviceMemoryPlan, DeviceSortStats, GpuError, LinearCost, Route, RoutePolicy,
};

fn adapter(binding: u64) -> AdapterSummary {
    AdapterSummary {
        name: "gpu".to_string(),
        kind: AdapterKind::Integrated,
        driver: String::new(),
        driver_info: String::new(),
        shader_int64: true,
        max_storage_buffer_binding_size: binding,
        max_buffer_size: binding,
        max_compute_workgroup_storage_size: 65_536,
        max_compute_invocations_per_workgroup: 256,
        max_compute_workgroups_per_dimension: 65_535,
    }
}

fn config() -> SortConfig {
    SortParameters::default().validate().unwrap()
}

fn cost(fixed_ns: f64, ns_per_byte: f64) -> LinearCost {
    LinearCost {
        fixed_ns,
        ns_per_byte,
    }
}

/// A GPU with a fixed cost of 2 ms and 1 ns per byte against a CPU of 3 ns per byte: the GPU is cheaper from
/// 1,000,000 bytes, 125,000 u64 keys.
fn policy() -> RoutePolicy {
    RoutePolicy {
        gpu: cost(2_000_000.0, 1.0),
        cpu: cost(0.0, 3.0),
        available_device_bytes: u64::MAX,
    }
}

#[test]
fn the_checks_come_in_order_device_limits_memory_cost() {
    let config = config();
    let small = adapter(128 << 20);
    let too_many = (16 << 20) + 1;
    let broke = RoutePolicy {
        available_device_bytes: 0,
        ..policy()
    };
    // No device beats every other reason.
    assert_eq!(
        choose_route(too_many, 8, &config, None, &broke),
        Route::Cpu(CpuReason::NoDevice)
    );
    // A sort beyond the limits of the adapter, even with no memory available.
    assert!(matches!(
        choose_route(too_many, 8, &config, Some(&small), &broke),
        Route::Cpu(CpuReason::TooLarge(GpuError::TooLarge { .. }))
    ));
    // A sort within the limits but beyond the memory, even when the GPU is cheaper.
    assert!(matches!(
        choose_route(1_000_000, 8, &config, Some(&small), &broke),
        Route::Cpu(CpuReason::OutOfMemory(GpuError::OutOfMemory { .. }))
    ));
    assert!(matches!(
        choose_route(1_000_000, 8, &config, Some(&small), &policy()),
        Route::Gpu { .. }
    ));
}

#[test]
fn exactly_the_planned_bytes_are_enough() {
    let config = config();
    let gpu = adapter(1 << 30);
    let keys = 1_000_000;
    let needed = DeviceMemoryPlan::new(keys, &config, &gpu)
        .unwrap()
        .device_bytes();
    let route = |available| {
        let policy = RoutePolicy {
            available_device_bytes: available,
            ..policy()
        };
        choose_route(keys, 8, &config, Some(&gpu), &policy)
    };
    assert!(matches!(route(needed), Route::Gpu { .. }));
    match route(needed - 1) {
        Route::Cpu(CpuReason::OutOfMemory(error)) => assert_eq!(
            error,
            GpuError::OutOfMemory {
                needed,
                available: needed - 1
            }
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_gpu_is_chosen_only_when_strictly_cheaper() {
    let config = config();
    let gpu = adapter(1 << 30);
    let route = |keys: usize, key_bytes: usize, policy: &RoutePolicy| {
        choose_route(keys, key_bytes, &config, Some(&gpu), policy)
    };
    // 125,000 u64 keys cost 3,000,000 ns on both.
    assert_eq!(
        route(125_000, 8, &policy()),
        Route::Cpu(CpuReason::Cheaper {
            gpu_ns: 3_000_000.0,
            cpu_ns: 3_000_000.0
        })
    );
    assert!(matches!(route(125_001, 8, &policy()), Route::Gpu { .. }));
    assert!(matches!(
        route(124_999, 8, &policy()),
        Route::Cpu(CpuReason::Cheaper { .. })
    ));
    // The bytes count, not the keys: 250,000 u32 keys are 1,000,000 bytes too.
    assert!(matches!(
        route(250_000, 4, &policy()),
        Route::Cpu(CpuReason::Cheaper { .. })
    ));
    assert!(matches!(route(250_001, 4, &policy()), Route::Gpu { .. }));
    // An estimate that is not a number keeps the block on the CPU.
    let unknown = RoutePolicy {
        gpu: cost(f64::NAN, 1.0),
        ..policy()
    };
    assert!(matches!(
        route(1_000_000, 8, &unknown),
        Route::Cpu(CpuReason::Cheaper { .. })
    ));
    // The costs measured on the development laptop in P09.7 and P10.2: 250 ms against 23.6 ms for 1,000,000 u64
    // keys, so the GPU is never chosen there.
    let laptop = RoutePolicy {
        gpu: cost(0.0, 250e6 / 8e6),
        cpu: cost(0.0, 23.6e6 / 8e6),
        available_device_bytes: u64::MAX,
    };
    for keys in [0, 1, 4_097, 1_000_000, 16_000_000] {
        assert!(matches!(
            route(keys, 8, &laptop),
            Route::Cpu(CpuReason::Cheaper { .. })
        ));
    }
}

fn keys(count: usize) -> Vec<f64> {
    (0..count)
        .map(|index| match index % 7 {
            0 => f64::NAN,
            1 => -0.0,
            _ => ((index * 7_919) % 1_000) as f64 - 500.5,
        })
        .collect()
}

fn encodings<K: SortKey>(keys: &[K]) -> Vec<u64> {
    keys.iter().map(|key| key.to_ordered()).collect()
}

fn expected(keys: &[f64]) -> Vec<u64> {
    let mut sorted = keys.to_vec();
    reference_sort(&mut sorted);
    encodings(&sorted)
}

#[test]
fn a_failed_gpu_sort_falls_back_to_the_cpu() {
    let input = keys(1_000);
    let route = Route::Gpu {
        gpu_ns: 1.0,
        cpu_ns: 2.0,
    };
    // The GPU fails without touching the keys, as device_sort does.
    let mut work = input.clone();
    let cpu_calls = Cell::new(0);
    let routed = sort_routed(
        &mut work,
        route.clone(),
        |_| Err(GpuError::Timeout),
        |keys| {
            cpu_calls.set(cpu_calls.get() + 1);
            reference_sort(keys);
        },
    );
    assert_eq!(
        routed.route,
        Route::Cpu(CpuReason::GpuFailed(GpuError::Timeout))
    );
    assert_eq!(routed.gpu, None);
    assert_eq!(cpu_calls.get(), 1);
    assert_eq!(encodings(&work), expected(&input));

    // A GPU sort that succeeds is not followed by the CPU.
    let mut work = input.clone();
    let stats = DeviceSortStats {
        leaves: 3,
        ..DeviceSortStats::default()
    };
    let routed = sort_routed(
        &mut work,
        route.clone(),
        |keys| {
            reference_sort(keys);
            Ok(stats.clone())
        },
        |_| panic!("the CPU must not run"),
    );
    assert_eq!(routed.route, route);
    assert_eq!(routed.gpu, Some(stats));
    assert_eq!(encodings(&work), expected(&input));

    // A CPU route never calls the GPU.
    let mut work = input.clone();
    let cpu_route = Route::Cpu(CpuReason::NoDevice);
    let routed = sort_routed(
        &mut work,
        cpu_route.clone(),
        |_| panic!("the GPU must not run"),
        reference_sort,
    );
    assert_eq!(routed.route, cpu_route);
    assert_eq!(encodings(&work), expected(&input));
}

#[test]
fn without_a_device_the_hybrid_sort_is_the_cpu_sort() {
    let input = keys(5_000);
    let mut work = input.clone();
    let routed = hybrid_sort(None, &mut work, &config(), &policy(), reference_sort);
    assert_eq!(routed.route, Route::Cpu(CpuReason::NoDevice));
    assert_eq!(encodings(&work), expected(&input));
}
