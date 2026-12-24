//! Checks the choice of a wgpu adapter (P09.2) on described adapters. No test needs a GPU.

use ralps_gpu::{choose, AdapterError, AdapterKind, AdapterSummary, Requirement};

fn adapter(name: &str, kind: AdapterKind, shader_int64: bool) -> AdapterSummary {
    AdapterSummary {
        name: name.to_string(),
        kind,
        driver: "driver".to_string(),
        driver_info: "1.0".to_string(),
        shader_int64,
        max_storage_buffer_binding_size: 128 << 20,
        max_buffer_size: 256 << 20,
        max_compute_workgroup_storage_size: 32 << 10,
        max_compute_invocations_per_workgroup: 256,
    }
}

#[test]
fn the_fastest_kind_of_gpu_is_chosen() {
    use AdapterKind::*;
    let adapters = [
        adapter("cpu", Software, true),
        adapter("vm", Virtual, true),
        adapter("igpu", Integrated, true),
        adapter("dgpu", Discrete, true),
        adapter("dgpu2", Discrete, true),
    ];
    for requirement in [Requirement::Hardware, Requirement::AnyAdapter] {
        // The first of two discrete GPUs.
        assert_eq!(choose(&adapters, requirement), Ok(3));
        assert_eq!(choose(&adapters[..3], requirement), Ok(2));
        assert_eq!(choose(&adapters[..2], requirement), Ok(1));
    }
    // This laptop: the Intel UHD Graphics is listed before llvmpipe.
    let laptop = [
        adapter("igpu", Integrated, true),
        adapter("llvmpipe", Software, true),
    ];
    assert_eq!(choose(&laptop, Requirement::Hardware), Ok(0));
    assert_eq!(choose(&laptop, Requirement::AnyAdapter), Ok(0));
}

#[test]
fn an_adapter_without_int64_is_never_chosen() {
    use AdapterKind::*;
    let adapters = [
        adapter("dgpu", Discrete, false),
        adapter("igpu", Integrated, true),
    ];
    assert_eq!(choose(&adapters, Requirement::Hardware), Ok(1));

    let none = [
        adapter("dgpu", Discrete, false),
        adapter("cpu", Software, false),
    ];
    let error = AdapterError::NoInt64 {
        adapters: vec!["dgpu".to_string(), "cpu".to_string()],
    };
    assert_eq!(choose(&none, Requirement::AnyAdapter), Err(error));
    assert_eq!(
        choose(&[], Requirement::AnyAdapter),
        Err(AdapterError::NoAdapter)
    );
}

#[test]
fn a_software_or_unknown_adapter_is_never_a_hardware_result() {
    use AdapterKind::*;
    assert!(Discrete.is_hardware() && Integrated.is_hardware() && Virtual.is_hardware());
    assert!(!Software.is_hardware() && !Unknown.is_hardware());

    // A CI runner: llvmpipe only, and a GPU without int64.
    let runner = [
        adapter("igpu", Integrated, false),
        adapter("llvmpipe", Software, true),
    ];
    let error = AdapterError::NoHardware {
        others: vec!["llvmpipe".to_string()],
    };
    assert_eq!(choose(&runner, Requirement::Hardware), Err(error));
    assert_eq!(choose(&runner, Requirement::AnyAdapter), Ok(1));

    // An adapter of unknown type is preferred to software, but is not hardware either.
    let unknown = [
        adapter("llvmpipe", Software, true),
        adapter("other", Unknown, true),
    ];
    assert_eq!(choose(&unknown, Requirement::AnyAdapter), Ok(1));
    let error = AdapterError::NoHardware {
        others: vec!["llvmpipe".to_string(), "other".to_string()],
    };
    assert_eq!(choose(&unknown, Requirement::Hardware), Err(error));
}
