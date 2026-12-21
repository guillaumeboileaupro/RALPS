//! Detection of the instruction sets at run time, compared with the description of the processor by the
//! operating system.

use ralps_cpu::{Isa, SupportedIsa, UnsupportedIsa};

/// Whether this machine has AVX2, without the detection of the standard library. `None` when the
/// system does not tell.
fn system_has_avx2() -> Option<bool> {
    if !cfg!(any(target_arch = "x86", target_arch = "x86_64")) {
        return Some(false);
    }
    let text = std::fs::read_to_string("/proc/cpuinfo").ok()?;
    let line = text.lines().find(|line| line.starts_with("flags"))?;
    Some(line.split_whitespace().any(|flag| flag == "avx2"))
}

#[test]
fn detection_agrees_with_the_operating_system() {
    let Some(avx2) = system_has_avx2() else {
        if cfg!(target_os = "linux") {
            panic!("/proc/cpuinfo could not be read");
        }
        return;
    };
    let fastest = if avx2 { Isa::Avx2 } else { Isa::Scalar };
    assert_eq!(SupportedIsa::detect().isa(), fastest);
    let requested = SupportedIsa::new(Isa::Avx2).map(SupportedIsa::isa);
    if avx2 {
        assert_eq!(requested, Ok(Isa::Avx2));
    } else {
        assert_eq!(requested, Err(UnsupportedIsa(Isa::Avx2)));
    }
}

#[test]
fn scalar_code_can_always_be_requested() {
    let scalar = SupportedIsa::new(Isa::Scalar).map(SupportedIsa::isa);
    assert_eq!(scalar, Ok(Isa::Scalar));
}

#[test]
fn an_unsupported_set_is_named_in_the_error() {
    let error: Box<dyn std::error::Error> = Box::new(UnsupportedIsa(Isa::Avx2));
    assert_eq!(error.to_string(), "this machine does not support avx2");
    assert_eq!(Isa::Scalar.to_string(), "scalar");
}
