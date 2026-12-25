//! Routing of P10.4 with real Vulkan adapters. These tests need a GPU or llvmpipe, so they are ignored by default:
//! run them with `cargo test --release -p ralps-gpu --test gpu_route -- --ignored --test-threads=1`.

use ralps_core::{reference_sort, SortConfig, SortKey, SortParameters};
use ralps_gpu::{
    hybrid_sort, open, vulkan_adapters, AdapterKind, AdapterSummary, CpuReason, GpuDevice,
    LinearCost, Requirement, Route, RoutePolicy,
};

/// An integrated GPU takes its buffers from main memory: keep a reserve, as `gpu_sort` does.
const MIN_AVAILABLE_BYTES: u64 = 3 << 30;

fn assert_memory_available() {
    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap();
    let kib: u64 = meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemAvailable:"))
        .and_then(|rest| rest.trim().trim_end_matches("kB").trim().parse().ok())
        .unwrap();
    assert!(
        kib * 1024 >= MIN_AVAILABLE_BYTES,
        "NOT RUN: {} MiB available, at least {} MiB needed",
        kib / 1024,
        MIN_AVAILABLE_BYTES >> 20
    );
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

/// Bits of a linear congruential sequence.
fn bits(count: usize, seed: u64) -> Vec<u64> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            state ^ (state >> 29)
        })
        .collect()
}

/// Sort `keys` with `hybrid_sort` and compare with `reference_sort` bit for bit. Returns the route.
fn routed<K: SortKey>(gpu: &GpuDevice, keys: &[K], policy: &RoutePolicy) -> Route {
    let mut work = keys.to_vec();
    let mut cpu_keys = None;
    let routed = hybrid_sort(Some(gpu), &mut work, &config(), policy, |keys| {
        cpu_keys = Some(keys.len());
        reference_sort(keys);
    });
    let mut expected = keys.to_vec();
    reference_sort(&mut expected);
    let bits = |keys: &[K]| keys.iter().map(|key| key.to_ordered()).collect::<Vec<_>>();
    assert!(
        bits(&work) == bits(&expected),
        "{:?}: not sorted",
        routed.route
    );
    // The GPU statistics exist exactly when the CPU did not run.
    assert_eq!(
        routed.gpu.is_some(),
        cpu_keys.is_none(),
        "{:?}",
        routed.route
    );
    routed.route
}

fn assert_routes(gpu: &GpuDevice, large: usize) {
    let to_gpu = RoutePolicy {
        gpu: cost(0.0, 0.0),
        cpu: cost(1.0, 1.0),
        available_device_bytes: u64::MAX,
    };
    let no_memory = RoutePolicy {
        available_device_bytes: 1 << 20,
        ..to_gpu
    };
    // The costs measured on the development laptop: 250 ms on the GPU, 23.6 ms on the CPU, for 1,000,000 u64 keys.
    let laptop = RoutePolicy {
        gpu: cost(0.0, 250e6 / 8e6),
        cpu: cost(0.0, 23.6e6 / 8e6),
        available_device_bytes: u64::MAX,
    };
    for count in [100_003, large] {
        let uniform = bits(count, 11);
        let floats: Vec<f64> = uniform
            .iter()
            .enumerate()
            .map(|(index, &bits)| match index % 9 {
                0 => f64::from_bits(0xfff0_0000_0000_0001 | (bits & 0xffff)),
                1 => -0.0,
                _ => (bits >> 12) as f64 - 1e15,
            })
            .collect();
        let small: Vec<i32> = uniform
            .iter()
            .map(|&bits| (bits % 3_001) as i32 - 1_500)
            .collect();
        for policy in [&to_gpu, &no_memory, &laptop] {
            let routes = [
                routed(gpu, &uniform, policy),
                routed(gpu, &floats, policy),
                routed(gpu, &small, policy),
            ];
            for route in routes {
                let expected = match policy {
                    _ if std::ptr::eq(policy, &to_gpu) => matches!(route, Route::Gpu { .. }),
                    _ if std::ptr::eq(policy, &no_memory) => {
                        matches!(route, Route::Cpu(CpuReason::OutOfMemory(_)))
                    }
                    _ => matches!(route, Route::Cpu(CpuReason::Cheaper { .. })),
                };
                assert!(expected, "{count} keys: {route:?}");
            }
        }
        eprintln!("{}: {count} keys routed as expected", gpu.summary.name);
    }
}

#[test]
#[ignore = "needs a GPU"]
fn the_hardware_adapter_routes_and_sorts() {
    assert_memory_available();
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let gpu = open(&adapters, Requirement::Hardware).unwrap();
    assert_routes(&gpu, 1_000_003);
}

#[test]
#[ignore = "needs llvmpipe"]
fn the_software_adapter_routes_and_sorts() {
    assert_memory_available();
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let software: Vec<_> = adapters
        .into_iter()
        .filter(|adapter| AdapterSummary::of_adapter(adapter).kind == AdapterKind::Software)
        .collect();
    let gpu = open(&software, Requirement::AnyAdapter).unwrap();
    assert_routes(&gpu, 200_003);
}
