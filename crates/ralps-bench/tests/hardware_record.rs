//! The hardware, build and raw timings of P11.4, from synthetic Linux files.

use std::fs;
use std::path::PathBuf;

use ralps_bench::{
    cpu_list_len, json_string, missing_fields, parse_size, peak_resident_bytes, read_caches,
    read_energy, reset_peak_resident, Cache, CpuTopology, RawTiming, Reading, BUILD,
    RAW_TIMING_FIELDS,
};

/// Two processors of each core, as `/proc/cpuinfo` lists them on x86.
fn x86(sockets: usize, cores: usize, threads: usize) -> String {
    let mut text = String::new();
    for socket in 0..sockets {
        for index in 0..cores * threads {
            let processor = socket * cores * threads + index;
            text.push_str(&format!(
                "processor\t: {processor}\nmodel name\t: Test CPU @ 2.70GHz\nphysical id\t: {socket}\n\
                 siblings\t: {}\ncpu cores\t: {cores}\nflags\t\t: fpu sse4_2 avx avx2 bmi2\n\n",
                cores * threads
            ));
        }
    }
    text
}

#[test]
fn the_topology_of_x86_processors() {
    let topology = CpuTopology::parse(&x86(1, 6, 2)).unwrap();
    assert_eq!(
        topology,
        CpuTopology {
            model: "Test CPU @ 2.70GHz".to_string(),
            logical: 12,
            sockets: 1,
            cores_per_socket: 6,
            threads_per_core: 2,
            vector_flags: vec!["sse4_2".to_string(), "avx2".to_string()],
        }
    );
    let two = CpuTopology::parse(&x86(2, 8, 1)).unwrap();
    assert_eq!(
        (
            two.logical,
            two.sockets,
            two.cores_per_socket,
            two.threads_per_core
        ),
        (16, 2, 8, 1)
    );
    assert!(topology
        .json()
        .contains("\"vector_flags\":[\"sse4_2\",\"avx2\"]"));
    // `avx` alone is not `avx2`, and `avx512f` is only found as a whole word.
    let text = x86(1, 1, 1).replace("avx avx2", "avx avx512fx");
    assert_eq!(CpuTopology::parse(&text).unwrap().vector_flags, ["sse4_2"]);
}

#[test]
fn the_topology_of_other_or_broken_files() {
    // ARM: no physical id, `Features` instead of `flags`; one socket is assumed.
    let arm = "processor\t: 0\nFeatures\t: fp asimd neon\ncpu cores\t: 2\n\nprocessor\t: 1\nFeatures\t: fp neon\n";
    let topology = CpuTopology::parse(arm).unwrap();
    assert_eq!(
        (
            topology.logical,
            topology.sockets,
            topology.threads_per_core
        ),
        (2, 1, 1)
    );
    assert_eq!(topology.model, "unknown");
    assert_eq!(topology.vector_flags, ["neon"]);
    assert_eq!(CpuTopology::parse(""), None);
    // No core count, zero cores, or counts that do not divide.
    assert_eq!(CpuTopology::parse("processor\t: 0\n"), None);
    assert_eq!(CpuTopology::parse("processor : 0\ncpu cores : 0\n"), None);
    assert_eq!(
        CpuTopology::parse(&x86(1, 4, 2).replace("cpu cores\t: 4", "cpu cores\t: 3")),
        None
    );
    assert_eq!(
        CpuTopology::parse("processor : 0\ncpu cores : many\n"),
        None
    );
}

#[test]
fn sizes_and_processor_lists_of_sysfs() {
    assert_eq!(parse_size("32K\n"), Some(32 << 10));
    assert_eq!(parse_size("12288K"), Some(12 << 20));
    assert_eq!(parse_size("2M"), Some(2 << 20));
    assert_eq!(parse_size("1G"), Some(1 << 30));
    assert_eq!(parse_size("640"), Some(640));
    assert_eq!(parse_size("K"), None);
    assert_eq!(parse_size("32KB"), None);
    assert_eq!(parse_size("-1K"), None);
    assert_eq!(parse_size(&format!("{}G", u64::MAX)), None);
    assert_eq!(cpu_list_len("0-11"), Some(12));
    assert_eq!(cpu_list_len("0,6\n"), Some(2));
    assert_eq!(cpu_list_len("0-3,8,10-11"), Some(7));
    assert_eq!(cpu_list_len("5"), Some(1));
    assert_eq!(cpu_list_len("3-1"), None);
    assert_eq!(cpu_list_len(""), None);
    assert_eq!(cpu_list_len("0-"), None);
}

fn scratch(name: &str) -> PathBuf {
    let directory =
        std::env::temp_dir().join(format!("ralps-hardware-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    directory
}

#[test]
fn caches_are_read_in_index_order() {
    let root = scratch("caches");
    let caches = [
        ("1", "Data", "32K", "0,6"),
        ("2", "Unified", "256K", "0,6"),
        ("3", "Unified", "12288K", "0-11"),
    ];
    for (index, (level, kind, size, shared)) in caches.iter().enumerate() {
        let cache = root.join(format!("index{index}"));
        fs::create_dir(&cache).unwrap();
        for (name, value) in [
            ("level", level),
            ("type", kind),
            ("size", size),
            ("shared_cpu_list", shared),
        ] {
            fs::write(cache.join(name), format!("{value}\n")).unwrap();
        }
    }
    // A cache with a broken file is left out, the next ones are still read, and the indexes after a gap are not.
    fs::create_dir(root.join("index3")).unwrap();
    fs::write(root.join("index3/level"), "4\n").unwrap();
    let last = root.join("index4");
    fs::create_dir(&last).unwrap();
    for (name, value) in [
        ("level", "4"),
        ("type", "Unified"),
        ("size", "64M"),
        ("shared_cpu_list", "0-11"),
    ] {
        fs::write(last.join(name), value).unwrap();
    }
    fs::create_dir(root.join("index6")).unwrap();
    let read = read_caches(&root);
    assert_eq!(read.len(), 4);
    assert_eq!((read[3].level, read[3].bytes), (4, 64 << 20));
    assert_eq!(
        read[2],
        Cache {
            level: 3,
            kind: "Unified".to_string(),
            bytes: 12 << 20,
            shared_by: 12
        }
    );
    assert_eq!(
        read[0].json(),
        "{\"level\":1,\"type\":\"Data\",\"bytes\":32768,\"shared_by\":2}"
    );
    assert!(read_caches(&root.join("absent")).is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_peak_and_the_energy_readings() {
    let status = "Name:\ttest\nVmPeak:\t  900 kB\nVmHWM:\t    1234 kB\nVmRSS:\t 1000 kB\n";
    assert_eq!(peak_resident_bytes(status), Some(1234 * 1024));
    assert_eq!(peak_resident_bytes("VmRSS: 1 kB\n"), None);
    assert_eq!(peak_resident_bytes("VmHWM: 12 MB\n"), None);
    let root = scratch("energy");
    fs::write(root.join("energy_uj"), "123456789\n").unwrap();
    fs::write(root.join("broken"), "n/a\n").unwrap();
    assert_eq!(
        read_energy(&root.join("energy_uj")),
        Reading::Value(123_456_789)
    );
    assert_eq!(
        read_energy(&root.join("energy_uj")).json(),
        "{\"value\":123456789}"
    );
    let Reading::Unavailable(reason) = read_energy(&root.join("broken")) else {
        panic!("a broken counter has no value");
    };
    assert!(reason.contains("does not hold a number"));
    let absent = read_energy(&root.join("absent"));
    assert!(
        absent.json().starts_with("{\"value\":null,\"reason\":"),
        "{}",
        absent.json()
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_peak_of_this_process_follows_a_large_allocation() {
    let read = || peak_resident_bytes(&fs::read_to_string("/proc/self/status").unwrap()).unwrap();
    reset_peak_resident().unwrap();
    let before = read();
    // `black_box` keeps the written block, which an optimized build could otherwise remove.
    let block = std::hint::black_box(vec![1_u8; 64 << 20]);
    let during = read();
    assert!(during >= before + (60 << 20), "{before} then {during}");
    assert_eq!(std::hint::black_box(&block)[(64 << 20) - 1], 1);
    drop(block);
    reset_peak_resident().unwrap();
    assert!(read() < before + (60 << 20));
}

#[test]
fn json_strings_are_escaped() {
    assert_eq!(json_string("plain"), "\"plain\"");
    assert_eq!(json_string("a\"b\\c"), "\"a\\\"b\\\\c\"");
    assert_eq!(json_string("tab\tnew\nline\r"), "\"tab\\tnew\\nline\\r\"");
    assert_eq!(json_string("\u{1}\u{1f}"), "\"\\u0001\\u001f\"");
    assert_eq!(json_string("Intel(R) é"), "\"Intel(R) é\"");
}

#[test]
fn a_raw_timing_has_every_field() {
    let timing = RawTiming {
        input: "uniform",
        dtype: "u64",
        n: 1_000,
        seed: 42,
        sha256: "ab",
        sorter: "parallel-4",
        workers: 4,
        repetition: 9,
        elapsed_ns: 12_345,
        peak_bytes: None,
        valid: true,
    };
    let line = timing.json();
    assert_eq!(
        line,
        "{\"input\":\"uniform\",\"dtype\":\"u64\",\"n\":1000,\"seed\":42,\"sha256\":\"ab\",\"sorter\":\"parallel-4\",\
         \"workers\":4,\"repetition\":9,\"elapsed_ns\":12345,\"peak_bytes\":null,\"valid\":true}"
    );
    assert!(missing_fields(&line, &RAW_TIMING_FIELDS).is_empty());
    let peak = RawTiming {
        peak_bytes: Some(7),
        ..timing
    };
    assert!(peak.json().contains("\"peak_bytes\":7,"));
}

#[test]
fn missing_fields_count_only_top_level_keys() {
    let required = ["n", "valid", "elapsed_ns"];
    assert_eq!(
        missing_fields("{\"n\":1,\"valid\":true,\"elapsed_ns\":3}", &required),
        Vec::<&str>::new()
    );
    // A key inside a nested object, or a string value equal to a field, is not a key of the line.
    let nested = "{\"n\":1,\"manifest\":{\"valid\":true},\"note\":\"elapsed_ns\"}";
    assert_eq!(missing_fields(nested, &required), ["valid", "elapsed_ns"]);
    let in_array = "{\"n\":1,\"list\":[{\"valid\":1}],\"elapsed_ns\":[1,2]}";
    assert_eq!(missing_fields(in_array, &required), ["valid"]);
    // An escaped quote does not end a string.
    let escaped = "{\"text\":\"a \\\" ,\\\"valid\\\":\",\"n\":2,\"elapsed_ns\":1}";
    assert_eq!(missing_fields(escaped, &required), ["valid"]);
    assert_eq!(missing_fields("not json", &required), required);
    assert_eq!(missing_fields("[\"n\",\"valid\"]", &required), required);
    assert_eq!(missing_fields("", &[]), Vec::<&str>::new());
}

#[test]
fn the_build_is_the_one_of_this_test() {
    let expected = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    assert_eq!(BUILD.profile, expected);
    assert!(!BUILD.opt_level.is_empty() && !BUILD.target.is_empty());
    assert!(BUILD
        .json()
        .starts_with(&format!("{{\"profile\":\"{expected}\",\"opt_level\":")));
    let native = ralps_bench::BuildInfo {
        rustflags: "-C target-cpu=native",
        ..BUILD
    };
    let json = native.json();
    assert!(
        json.ends_with(",\"rustflags\":\"-C target-cpu=native\"}"),
        "{json}"
    );
}

#[test]
fn graphics_cards_of_sysfs() {
    let root = scratch("drm");
    for name in [
        "card1",
        "card0",
        "card1-DP-1",
        "renderD128",
        "card",
        "cardX",
    ] {
        fs::create_dir_all(root.join(name).join("device")).unwrap();
    }
    fs::write(root.join("card1/device/vendor"), "0x8086\n").unwrap();
    fs::write(root.join("card1/device/device"), "0x9bc4\n").unwrap();
    let driver = root.join("drivers/i915");
    fs::create_dir_all(&driver).unwrap();
    std::os::unix::fs::symlink(&driver, root.join("card1/device/driver")).unwrap();
    fs::write(
        root.join("card0/device/mem_info_vram_total"),
        "8589934592\n",
    )
    .unwrap();
    let cards = ralps_bench::read_drm_cards(&root);
    let names: Vec<_> = cards.iter().map(|card| card.name.as_str()).collect();
    assert_eq!(names, ["card0", "card1"]);
    assert_eq!(cards[0].vram_bytes, Some(8 << 30));
    assert_eq!(cards[0].driver, None);
    assert_eq!(
        cards[1].json(),
        "{\"name\":\"card1\",\"vendor\":\"0x8086\",\"device\":\"0x9bc4\",\"driver\":\"i915\",\"vram_bytes\":null}"
    );
    assert!(ralps_bench::read_drm_cards(&root.join("absent")).is_empty());
    fs::remove_dir_all(root).unwrap();
}
