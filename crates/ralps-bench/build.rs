//! Records how the measurement programs were compiled (P11.4), so that their raw results can name the flags.

use std::env;

fn main() {
    for variable in [
        "PROFILE",
        "OPT_LEVEL",
        "DEBUG",
        "TARGET",
        "CARGO_ENCODED_RUSTFLAGS",
    ] {
        println!("cargo:rerun-if-env-changed={variable}");
    }
    let value = |name: &str| env::var(name).unwrap_or_default();
    // The encoded flags are separated by the unit separator.
    let rustflags = value("CARGO_ENCODED_RUSTFLAGS").replace('\u{1f}', " ");
    println!("cargo:rustc-env=RALPS_BUILD_PROFILE={}", value("PROFILE"));
    println!(
        "cargo:rustc-env=RALPS_BUILD_OPT_LEVEL={}",
        value("OPT_LEVEL")
    );
    println!("cargo:rustc-env=RALPS_BUILD_DEBUG={}", value("DEBUG"));
    println!("cargo:rustc-env=RALPS_BUILD_TARGET={}", value("TARGET"));
    println!("cargo:rustc-env=RALPS_BUILD_RUSTFLAGS={rustflags}");
}
