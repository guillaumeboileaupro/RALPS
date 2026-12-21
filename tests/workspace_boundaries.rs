//! Checks the crate boundaries of ARCHITECTURE.md against the resolved dependency graph.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

/// Every package in the resolved graph for the given selection, without development dependencies.
fn selected_packages(options: &[&str]) -> BTreeSet<String> {
    let output = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["tree", "--locked", "--offline", "--prefix", "none"])
        .args(["--edges", "normal,build", "--target", "all"])
        .args(options)
        .output()
        .expect("cargo tree must start");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    text.lines()
        .filter_map(|line| line.split_whitespace().next())
        .map(String::from)
        .collect()
}

/// Every package that `package` depends on, directly or not.
fn dependencies(package: &str, options: &[&str]) -> BTreeSet<String> {
    let mut names = selected_packages(&[&["--package", package], options].concat());
    assert!(
        names.remove(package),
        "{package} is missing from its own tree"
    );
    names
}

fn workspace_names(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn core_has_no_dependencies() {
    assert_eq!(
        dependencies("ralps-core", &["--all-features"]),
        workspace_names(&[])
    );
}

/// A new external package must be reviewed before it is added here (AGENTS.md).
#[test]
fn external_packages_are_the_reviewed_ones() {
    let external: BTreeSet<String> = selected_packages(&["--workspace", "--all-features"])
        .into_iter()
        .filter(|name| !name.starts_with("ralps"))
        .collect();
    let reviewed = [
        "crossbeam-deque",
        "crossbeam-epoch",
        "crossbeam-utils",
        "either",
        "rayon",
        "rayon-core",
    ];
    assert_eq!(external, workspace_names(&reviewed));
    let gpu = dependencies("ralps-gpu", &["--all-features"]);
    assert_eq!(gpu, workspace_names(&["ralps-core"]));
}

#[test]
fn backends_depend_on_core_but_not_on_each_other() {
    for backend in ["ralps-cpu", "ralps-gpu"] {
        let ralps: BTreeSet<String> = dependencies(backend, &["--all-features"])
            .into_iter()
            .filter(|name| name.starts_with("ralps"))
            .collect();
        assert_eq!(ralps, workspace_names(&["ralps-core"]), "{backend}");
    }
}

#[test]
fn gpu_backend_is_optional() {
    assert!(!dependencies("ralps", &[]).contains("ralps-gpu"));
    assert!(dependencies("ralps", &["--features", "gpu"]).contains("ralps-gpu"));
}

#[test]
fn production_crates_do_not_depend_on_the_benchmarks() {
    for package in ["ralps", "ralps-core", "ralps-cpu", "ralps-gpu"] {
        let names = dependencies(package, &["--all-features"]);
        assert!(!names.contains("ralps-bench"), "{package}");
    }
    assert!(dependencies("ralps-bench", &[]).contains("ralps"));
}

#[test]
fn default_root_commands_select_every_crate_except_the_gpu_backend() {
    let expected = ["ralps", "ralps-bench", "ralps-core", "ralps-cpu"];
    let selected: BTreeSet<String> = selected_packages(&[])
        .into_iter()
        .filter(|name| name.starts_with("ralps"))
        .collect();
    assert_eq!(selected, workspace_names(&expected));
    assert!(selected_packages(&["--workspace"]).contains("ralps-gpu"));
}

#[test]
fn every_crate_forbids_unsafe_code() {
    // The disjoint writes of the parallel steps are proved by the compiler only without unsafe code.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &Path| fs::read_to_string(path).unwrap();
    let workspace = read(&root.join("Cargo.toml"));
    assert!(workspace.contains("[workspace.lints.rust]\nunsafe_code = \"forbid\"\n"));
    let crates = fs::read_dir(root.join("crates")).unwrap();
    let manifests = crates.map(|entry| read(&entry.unwrap().path().join("Cargo.toml")));
    let manifests: Vec<String> = manifests.chain([workspace]).collect();
    assert_eq!(manifests.len(), 5);
    for manifest in manifests {
        // Cargo does not let a crate that inherits these lints change them.
        assert!(
            manifest.contains("[lints]\nworkspace = true\n"),
            "{manifest}"
        );
    }
}
