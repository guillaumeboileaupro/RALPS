//! The crossover of P10.5 against the rule of `choose_route`: no GPU is needed.

use ralps_core::{SortConfig, SortParameters};
use ralps_gpu::{
    choose_route, crossover, AdapterKind, AdapterSummary, Crossover, LinearCost, Route, RoutePolicy,
};

fn cost(fixed_ns: f64, ns_per_byte: f64) -> LinearCost {
    LinearCost {
        fixed_ns,
        ns_per_byte,
    }
}

#[test]
fn each_case_of_two_lines() {
    // A fixed cost of 2 ms and 1 ns per byte against 3 ns per byte: they cross at 1,000,000 bytes.
    assert_eq!(
        crossover(&cost(2e6, 1.0), &cost(0.0, 3.0)),
        Crossover::Above { bytes: 1e6 }
    );
    // A GPU without fixed cost but with a steeper line is cheaper only for small blocks.
    assert_eq!(
        crossover(&cost(0.0, 3.0), &cost(1e6, 1.0)),
        Crossover::Below { bytes: 5e5 }
    );
    // Cheaper everywhere: lower or equal fixed cost and a lower slope, or the same slope and a lower fixed cost.
    assert_eq!(
        crossover(&cost(-5.0, 1.0), &cost(0.0, 3.0)),
        Crossover::Always
    );
    assert_eq!(
        crossover(&cost(1.0, 2.0), &cost(2.0, 2.0)),
        Crossover::Always
    );
    // Equal lines, a GPU line above the CPU line, or lines that cross below zero bytes.
    assert_eq!(
        crossover(&cost(1.0, 2.0), &cost(1.0, 2.0)),
        Crossover::Never
    );
    assert_eq!(
        crossover(&cost(5.0, 3.0), &cost(1.0, 2.0)),
        Crossover::Never
    );
    assert_eq!(
        crossover(&cost(0.0, 3.0), &cost(0.0, 1.0)),
        Crossover::Never
    );
    assert_eq!(
        crossover(&cost(0.0, 1.0), &cost(0.0, 3.0)),
        Crossover::Above { bytes: 0.0 }
    );
    // A cost that is not finite.
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            crossover(&cost(bad, 1.0), &cost(0.0, 3.0)),
            Crossover::Never
        );
        assert_eq!(
            crossover(&cost(0.0, 1.0), &cost(0.0, bad)),
            Crossover::Never
        );
    }
    // The laptop of P09.7 and P10.2: 250 ms against 23.6 ms for 8,000,000 bytes.
    assert_eq!(
        crossover(&cost(0.0, 250e6 / 8e6), &cost(0.0, 23.6e6 / 8e6)),
        Crossover::Never
    );
}

fn adapter() -> AdapterSummary {
    AdapterSummary {
        name: "gpu".to_string(),
        kind: AdapterKind::Integrated,
        driver: String::new(),
        driver_info: String::new(),
        shader_int64: true,
        max_storage_buffer_binding_size: 1 << 40,
        max_buffer_size: 1 << 40,
        max_compute_workgroup_storage_size: 65_536,
        max_compute_invocations_per_workgroup: 256,
        max_compute_workgroups_per_dimension: 65_535,
    }
}

fn config() -> SortConfig {
    SortParameters::default().validate().unwrap()
}

/// Whether the crossover sends a block of `bytes` bytes to the GPU.
fn gpu_at(crossover: Crossover, bytes: f64) -> bool {
    match crossover {
        Crossover::Never => false,
        Crossover::Always => true,
        Crossover::Above { bytes: limit } => bytes > limit,
        Crossover::Below { bytes: limit } => bytes < limit,
    }
}

#[test]
fn the_crossover_agrees_with_the_router() {
    let (adapter, config) = (adapter(), config());
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut checked = 0;
    let mut gpu_routes = 0;
    for _ in 0..2_000 {
        // Fixed costs from -10 ms to 10 ms, slopes from 0 to 40 ns per byte, a few of them equal.
        let mut line = || {
            let fixed = (next() % 20_000_001) as f64 - 10_000_000.0;
            let slope = (next() % 41) as f64 * if next() % 4 == 0 { 1.0 } else { 0.97 };
            cost(fixed, slope)
        };
        let (gpu, cpu) = (line(), line());
        let crossing = crossover(&gpu, &cpu);
        let policy = RoutePolicy {
            gpu,
            cpu,
            available_device_bytes: u64::MAX,
        };
        for _ in 0..8 {
            let keys = (next() % 3_000_000) as usize;
            let bytes = keys as f64;
            // Skip sizes where rounding could decide: within a millionth of the costs of the crossing.
            let difference = gpu.estimate_bytes(bytes) - cpu.estimate_bytes(bytes);
            let scale = gpu.estimate_bytes(bytes).abs() + cpu.estimate_bytes(bytes).abs() + 1.0;
            if difference.abs() < 1e-6 * scale {
                continue;
            }
            let routed = matches!(
                choose_route(keys, 1, &config, Some(&adapter), &policy),
                Route::Gpu { .. }
            );
            assert_eq!(
                gpu_at(crossing, bytes),
                routed,
                "{gpu:?} {cpu:?} {crossing:?} at {keys} bytes"
            );
            checked += 1;
            gpu_routes += usize::from(routed);
        }
    }
    // Both routes were tried many times.
    assert!(
        checked > 10_000 && gpu_routes > 2_000 && checked - gpu_routes > 2_000,
        "{checked} {gpu_routes}"
    );
}
