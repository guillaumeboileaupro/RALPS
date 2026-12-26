//! The hardware, build and raw timings of a measurement (P11.4, BENCHMARKS.md).
//!
//! The parsers take the text of the Linux files, so that they can be tested without the machine. A value that the
//! system does not give is `None`, and the programs write it as `null` with the reason, never as a guess.
//!
//! [`RawTiming`] is one measured repetition with every field that BENCHMARKS.md asks for. [`missing_fields`] checks
//! a written line against [`RAW_TIMING_FIELDS`], so that a program can verify its own output, and
//! [`RawTiming::parse`] reads the line again for the statistics of P11.5.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// How this crate was compiled, from its build script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildInfo {
    pub profile: &'static str,
    pub opt_level: &'static str,
    pub debug: &'static str,
    pub target: &'static str,
    /// The flags of `RUSTFLAGS` or of the Cargo configuration, separated by spaces. Empty without flags.
    pub rustflags: &'static str,
}

/// The build of the running program.
pub const BUILD: BuildInfo = BuildInfo {
    profile: env!("RALPS_BUILD_PROFILE"),
    opt_level: env!("RALPS_BUILD_OPT_LEVEL"),
    debug: env!("RALPS_BUILD_DEBUG"),
    target: env!("RALPS_BUILD_TARGET"),
    rustflags: env!("RALPS_BUILD_RUSTFLAGS"),
};

impl BuildInfo {
    pub fn json(&self) -> String {
        format!(
            "{{\"profile\":{},\"opt_level\":{},\"debug\":{},\"target\":{},\"rustflags\":{}}}",
            json_string(self.profile),
            json_string(self.opt_level),
            json_string(self.debug),
            json_string(self.target),
            json_string(self.rustflags),
        )
    }
}

/// A JSON string with the escapes of RFC 8259.
pub fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if u32::from(control) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(control));
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// `Some(value)` as JSON, `None` as `null`.
fn json_option(value: Option<impl ToString>) -> String {
    value.map_or("null".to_string(), |value| value.to_string())
}

/// The processors of `/proc/cpuinfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuTopology {
    pub model: String,
    pub logical: usize,
    pub sockets: usize,
    pub cores_per_socket: usize,
    /// Logical processors per core: 2 with simultaneous multithreading.
    pub threads_per_core: usize,
    /// The vector extensions among `sse4_2`, `avx2`, `avx512f` and `neon` that the first processor has.
    pub vector_flags: Vec<String>,
}

const VECTOR_FLAGS: [&str; 4] = ["sse4_2", "avx2", "avx512f", "neon"];

impl CpuTopology {
    /// `None` when the text has no processor or no core count, or when the counts do not divide.
    pub fn parse(cpuinfo: &str) -> Option<Self> {
        let value = |line: &str| {
            line.split_once(':')
                .map(|(_, value)| value.trim().to_string())
        };
        let mut logical = 0;
        let mut sockets: Vec<String> = Vec::new();
        let (mut model, mut cores, mut flags) = (None, None, None);
        for line in cpuinfo.lines() {
            let key = line.split(':').next().unwrap_or("").trim();
            match key {
                "processor" => logical += 1,
                "physical id" => {
                    let id = value(line)?;
                    if !sockets.contains(&id) {
                        sockets.push(id);
                    }
                }
                "model name" | "Model" if model.is_none() => model = value(line),
                "cpu cores" if cores.is_none() => cores = value(line)?.parse::<usize>().ok(),
                "flags" | "Features" if flags.is_none() => flags = value(line),
                _ => {}
            }
        }
        let sockets = sockets.len().max(1);
        let cores_per_socket = cores.filter(|&cores| cores > 0)?;
        let physical = sockets.checked_mul(cores_per_socket)?;
        if logical == 0 || logical % physical != 0 {
            return None;
        }
        let flags = flags.unwrap_or_default();
        let present: Vec<&str> = flags.split_whitespace().collect();
        Some(Self {
            model: model.unwrap_or_else(|| "unknown".to_string()),
            logical,
            sockets,
            cores_per_socket,
            threads_per_core: logical / physical,
            vector_flags: VECTOR_FLAGS
                .iter()
                .filter(|flag| present.contains(flag))
                .map(|flag| flag.to_string())
                .collect(),
        })
    }

    pub fn json(&self) -> String {
        let flags: Vec<String> = self
            .vector_flags
            .iter()
            .map(|flag| json_string(flag))
            .collect();
        format!(
            "{{\"model\":{},\"logical\":{},\"sockets\":{},\"cores_per_socket\":{},\"threads_per_core\":{},\
             \"vector_flags\":[{}]}}",
            json_string(&self.model),
            self.logical,
            self.sockets,
            self.cores_per_socket,
            self.threads_per_core,
            flags.join(","),
        )
    }
}

/// A size of sysfs such as `32K`, `12288K` or `1M`, in bytes. `None` when it does not parse or overflows.
pub fn parse_size(text: &str) -> Option<u64> {
    let text = text.trim();
    let (number, unit) = match text
        .char_indices()
        .find(|(_, character)| !character.is_ascii_digit())
    {
        Some((index, _)) => text.split_at(index),
        None => (text, ""),
    };
    let factor: u64 = match unit {
        "" => 1,
        "K" => 1 << 10,
        "M" => 1 << 20,
        "G" => 1 << 30,
        _ => return None,
    };
    number.parse::<u64>().ok()?.checked_mul(factor)
}

/// Number of processors of a list such as `0-11` or `0,6`. `None` when it does not parse or a range is reversed.
pub fn cpu_list_len(text: &str) -> Option<usize> {
    let mut total = 0_usize;
    for part in text.trim().split(',') {
        let count = match part.split_once('-') {
            Some((first, last)) => {
                let (first, last) = (first.parse::<usize>().ok()?, last.parse::<usize>().ok()?);
                last.checked_sub(first)? + 1
            }
            None => {
                part.parse::<usize>().ok()?;
                1
            }
        };
        total = total.checked_add(count)?;
    }
    Some(total)
}

/// One cache of the first processor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cache {
    pub level: u32,
    /// `Data`, `Instruction` or `Unified`.
    pub kind: String,
    pub bytes: u64,
    /// Logical processors that share it.
    pub shared_by: usize,
}

impl Cache {
    pub fn json(&self) -> String {
        format!(
            "{{\"level\":{},\"type\":{},\"bytes\":{},\"shared_by\":{}}}",
            self.level,
            json_string(&self.kind),
            self.bytes,
            self.shared_by,
        )
    }
}

/// The caches under a directory such as `/sys/devices/system/cpu/cpu0/cache`, in the order of their `index`
/// directories. A cache whose files are missing or do not parse is left out.
pub fn read_caches(directory: &Path) -> Vec<Cache> {
    let mut caches = Vec::new();
    for index in 0.. {
        let cache = directory.join(format!("index{index}"));
        if !cache.is_dir() {
            break;
        }
        let read = |name: &str| fs::read_to_string(cache.join(name)).ok();
        let parsed = (|| {
            Some(Cache {
                level: read("level")?.trim().parse().ok()?,
                kind: read("type")?.trim().to_string(),
                bytes: parse_size(&read("size")?)?,
                shared_by: cpu_list_len(&read("shared_cpu_list")?)?,
            })
        })();
        caches.extend(parsed);
    }
    caches
}

/// The largest resident memory of the process since its start or the last reset, `VmHWM` of `/proc/self/status`,
/// in bytes.
pub fn peak_resident_bytes(status: &str) -> Option<u64> {
    let line = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))?;
    let kib: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    kib.checked_mul(1024)
}

/// Reset the peak of [`peak_resident_bytes`] to the current resident memory (Linux 4.0 and later).
pub fn reset_peak_resident() -> std::io::Result<()> {
    fs::write("/proc/self/clear_refs", "5")
}

/// A reading that the system may refuse: the value, or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading<T> {
    Value(T),
    Unavailable(String),
}

impl<T: ToString> Reading<T> {
    /// `{"value":...}` or `{"value":null,"reason":"..."}`.
    pub fn json(&self) -> String {
        match self {
            Self::Value(value) => format!("{{\"value\":{}}}", value.to_string()),
            Self::Unavailable(reason) => {
                format!("{{\"value\":null,\"reason\":{}}}", json_string(reason))
            }
        }
    }
}

/// The energy counter of a RAPL domain such as `/sys/class/powercap/intel-rapl:0/energy_uj`, in microjoules.
pub fn read_energy(path: &Path) -> Reading<u64> {
    match fs::read_to_string(path) {
        Ok(text) => match text.trim().parse() {
            Ok(value) => Reading::Value(value),
            Err(_) => Reading::Unavailable(format!("{} does not hold a number", path.display())),
        },
        Err(error) => Reading::Unavailable(format!("{}: {error}", path.display())),
    }
}

/// One measured repetition (BENCHMARKS.md). The commit, compiler, flags and hardware are on the header lines of the
/// same file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawTiming<'a> {
    pub input: &'a str,
    pub dtype: &'a str,
    pub n: usize,
    pub seed: u64,
    /// SHA-256 of the input keys.
    pub sha256: &'a str,
    pub sorter: &'a str,
    /// Workers of the sorter: 1 for the sorters on one thread.
    pub workers: usize,
    /// Index of the measured repetition, from 0.
    pub repetition: usize,
    pub elapsed_ns: u64,
    /// Peak resident memory of the process during the measurement of this input, shared by its sorters.
    pub peak_bytes: Option<u64>,
    /// The output had the bits of the reference sort.
    pub valid: bool,
}

/// The fields that every line of [`RawTiming`] has.
pub const RAW_TIMING_FIELDS: [&str; 11] = [
    "input",
    "dtype",
    "n",
    "seed",
    "sha256",
    "sorter",
    "workers",
    "repetition",
    "elapsed_ns",
    "peak_bytes",
    "valid",
];

impl RawTiming<'_> {
    pub fn json(&self) -> String {
        format!(
            "{{\"input\":{},\"dtype\":{},\"n\":{},\"seed\":{},\"sha256\":{},\"sorter\":{},\"workers\":{},\
             \"repetition\":{},\"elapsed_ns\":{},\"peak_bytes\":{},\"valid\":{}}}",
            json_string(self.input),
            json_string(self.dtype),
            self.n,
            self.seed,
            json_string(self.sha256),
            json_string(self.sorter),
            self.workers,
            self.repetition,
            self.elapsed_ns,
            json_option(self.peak_bytes),
            self.valid,
        )
    }
}

/// The fields of `required` that are not keys of the JSON object `line`, in the order of `required`. A key counts
/// only at the top level of the object, outside strings.
pub fn missing_fields<'a>(line: &str, required: &[&'a str]) -> Vec<&'a str> {
    let keys = top_level_keys(line);
    required
        .iter()
        .copied()
        .filter(|field| !keys.iter().any(|key| key == field))
        .collect()
}

/// The keys of the top-level object of `line`, or no key when it is not an object.
fn top_level_keys(line: &str) -> Vec<String> {
    let line = line.trim();
    if !line.starts_with('{') {
        return Vec::new();
    }
    let mut keys = Vec::new();
    let mut depth = 0_usize;
    let mut chars = line.chars().peekable();
    // A string at depth 1 right after `{` or `,` is a key.
    let mut expect_key = false;
    while let Some(character) = chars.next() {
        match character {
            '{' | '[' => {
                depth += 1;
                expect_key = character == '{' && depth == 1;
            }
            '}' | ']' => depth = depth.saturating_sub(1),
            ',' => expect_key = depth == 1,
            '"' => {
                let mut text = String::new();
                while let Some(inner) = chars.next() {
                    match inner {
                        '\\' => {
                            text.push(inner);
                            text.extend(chars.next());
                        }
                        '"' => break,
                        other => text.push(other),
                    }
                }
                if expect_key && depth == 1 {
                    keys.push(text);
                }
                expect_key = false;
            }
            _ => {}
        }
    }
    keys
}

/// The keys and raw values of the top-level object of `line`, in order: a string value keeps its quotes, and a
/// nested object or array is one value. `None` when `line` is not one complete object or a string is not closed.
pub fn top_level_fields(line: &str) -> Option<Vec<(&str, &str)>> {
    let line = line.trim();
    let bytes = line.as_bytes();
    if bytes.first() != Some(&b'{') || bytes.last() != Some(&b'}') {
        return None;
    }
    let mut fields = Vec::new();
    let mut depth = 0_usize;
    let mut key = None;
    let mut value_start = None;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => {
                let end = string_end(bytes, index)?;
                if depth == 1 && key.is_none() {
                    key = Some(&line[index + 1..end]);
                }
                index = end;
            }
            b':' if depth == 1 => value_start = Some(index + 1),
            b'{' | b'[' => depth += 1,
            separator @ (b',' | b'}') if depth == 1 => {
                match (key.take(), value_start.take()) {
                    (Some(name), Some(start)) => fields.push((name, line[start..index].trim())),
                    // Only `{}` may close without a field.
                    (None, None) if separator == b'}' && fields.is_empty() => {}
                    _ => return None,
                }
                if separator == b'}' {
                    // The object must end here.
                    return (index + 1 == bytes.len()).then_some(fields);
                }
            }
            b'}' | b']' => depth = depth.checked_sub(1)?,
            _ => {}
        }
        index += 1;
    }
    None
}

/// The index of the quote that closes the string opened at `start`.
fn string_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'"' => return Some(index),
            _ => index += 1,
        }
    }
    None
}

impl<'a> RawTiming<'a> {
    /// Read a line written by [`RawTiming::json`]. `None` when a field of [`RAW_TIMING_FIELDS`] is missing, repeated or
    /// of the wrong type, or when a string has an escape: the programs write names without one.
    pub fn parse(line: &'a str) -> Option<Self> {
        let fields = top_level_fields(line)?;
        let value = |name: &str| {
            let mut found = fields
                .iter()
                .filter(|(key, _)| *key == name)
                .map(|(_, value)| *value);
            let first = found.next()?;
            found.next().is_none().then_some(first)
        };
        let text = |name: &str| {
            let inner = value(name)?.strip_prefix('"')?.strip_suffix('"')?;
            (!inner.contains(['"', '\\'])).then_some(inner)
        };
        let number = |name: &str| value(name)?.parse::<u64>().ok();
        let count = |name: &str| value(name)?.parse::<usize>().ok();
        Some(Self {
            input: text("input")?,
            dtype: text("dtype")?,
            n: count("n")?,
            seed: number("seed")?,
            sha256: text("sha256")?,
            sorter: text("sorter")?,
            workers: count("workers")?,
            repetition: count("repetition")?,
            elapsed_ns: number("elapsed_ns")?,
            peak_bytes: match value("peak_bytes")? {
                "null" => None,
                bytes => Some(bytes.parse().ok()?),
            },
            valid: match value("valid")? {
                "true" => true,
                "false" => false,
                _ => return None,
            },
        })
    }
}

/// A graphics card of `/sys/class/drm`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrmCard {
    /// `card0`, `card1`...
    pub name: String,
    /// PCI vendor and device identifiers, such as `0x8086` and `0x9bc4`.
    pub vendor: Option<String>,
    pub device: Option<String>,
    /// Name of the kernel driver, such as `i915` or `amdgpu`.
    pub driver: Option<String>,
    /// Dedicated memory, when the driver gives it (`mem_info_vram_total` of amdgpu). An integrated GPU has none.
    pub vram_bytes: Option<u64>,
}

impl DrmCard {
    pub fn json(&self) -> String {
        let text =
            |value: &Option<String>| value.as_deref().map_or("null".to_string(), json_string);
        format!(
            "{{\"name\":{},\"vendor\":{},\"device\":{},\"driver\":{},\"vram_bytes\":{}}}",
            json_string(&self.name),
            text(&self.vendor),
            text(&self.device),
            text(&self.driver),
            json_option(self.vram_bytes),
        )
    }
}

/// The cards under a directory such as `/sys/class/drm`, by name. Connectors such as `card1-DP-1` and render nodes
/// are left out.
pub fn read_drm_cards(directory: &Path) -> Vec<DrmCard> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut cards: Vec<DrmCard> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| {
            name.strip_prefix("card").is_some_and(|number| {
                !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
            })
        })
        .map(|name| {
            let device = directory.join(&name).join("device");
            let read = |file: &str| {
                fs::read_to_string(device.join(file))
                    .ok()
                    .map(|text| text.trim().to_string())
            };
            let driver = fs::read_link(device.join("driver"))
                .ok()
                .and_then(|link| link.file_name()?.to_str().map(str::to_string));
            DrmCard {
                vendor: read("vendor"),
                device: read("device"),
                driver,
                vram_bytes: read("mem_info_vram_total").and_then(|text| text.parse().ok()),
                name,
            }
        })
        .collect();
    cards.sort_by(|first, second| first.name.cmp(&second.name));
    cards
}
