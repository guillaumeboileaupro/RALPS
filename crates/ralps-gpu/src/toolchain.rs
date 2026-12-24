//! Detection of the CUDA compiler and of the NVIDIA driver and devices (P09.1).
//!
//! The probe runs `nvcc --version` and `nvidia-smi --query-gpu=driver_version,compute_cap --format=csv,noheader`.
//! It reads versions only: it starts no kernel and allocates no device memory. No minimum version is required: the
//! GPU tasks after P09.1 use wgpu over Vulkan, and CUDA bindings would be chosen only on a machine with an NVIDIA
//! device.

use std::fmt;
use std::io::ErrorKind;
use std::process::Command;

/// The compiler program.
pub const COMPILER: &str = "nvcc";
/// The driver program.
pub const DRIVER: &str = "nvidia-smi";

/// A version `major.minor`, such as a CUDA release or a compute capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// The driver version and the compute capability of each device, in the order of `nvidia-smi`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Devices {
    pub driver: String,
    pub compute_capabilities: Vec<Version>,
}

/// A usable CUDA toolchain: a compiler, a driver and at least one device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CudaToolchain {
    pub compiler: Version,
    pub devices: Devices,
}

/// Why a part of the toolchain cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolchainError {
    /// The program is not on the path.
    Missing { program: &'static str },
    /// The program could not start for another reason, or ended with an error. `status` is `None` when a signal
    /// stopped it or it did not start.
    Failed {
        program: &'static str,
        status: Option<i32>,
        message: String,
    },
    /// The program succeeded, but its output does not have the expected form.
    Unparsable {
        program: &'static str,
        output: String,
    },
    /// The driver answered and lists no device.
    NoDevice,
}

impl fmt::Display for ToolchainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing { program } => write!(f, "{program} not found"),
            Self::Failed {
                program,
                status,
                message,
            } => match status {
                Some(code) => write!(f, "{program} exited with {code}: {message}"),
                None => write!(f, "{program} did not finish: {message}"),
            },
            Self::Unparsable { program, output } => {
                write!(f, "unexpected output of {program}: {output:?}")
            }
            Self::NoDevice => write!(f, "{DRIVER} lists no device"),
        }
    }
}

impl std::error::Error for ToolchainError {}

/// The standard output of a program that exited with status 0.
pub trait Runner {
    fn run(&self, program: &'static str, args: &[&str]) -> Result<String, ToolchainError>;
}

/// Runs the programs of the system.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemRunner;

/// At most this many characters of an error output are kept.
const MESSAGE_CHARS: usize = 200;

fn shorten(text: &str) -> String {
    text.trim().chars().take(MESSAGE_CHARS).collect()
}

impl Runner for SystemRunner {
    fn run(&self, program: &'static str, args: &[&str]) -> Result<String, ToolchainError> {
        let output =
            Command::new(program)
                .args(args)
                .output()
                .map_err(|error| match error.kind() {
                    ErrorKind::NotFound => ToolchainError::Missing { program },
                    _ => ToolchainError::Failed {
                        program,
                        status: None,
                        message: shorten(&error.to_string()),
                    },
                })?;
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        if !output.status.success() {
            // nvidia-smi writes its errors on the standard output.
            let message = [text(&output.stderr), text(&output.stdout)].join(" ");
            return Err(ToolchainError::Failed {
                program,
                status: output.status.code(),
                message: shorten(&message),
            });
        }
        Ok(text(&output.stdout))
    }
}

/// Each part of the toolchain, checked separately, so that one missing part does not hide the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolchainReport {
    pub compiler: Result<Version, ToolchainError>,
    pub devices: Result<Devices, ToolchainError>,
}

impl ToolchainReport {
    /// The toolchain if every part can be used, otherwise the error of the compiler, then of the driver.
    pub fn into_toolchain(self) -> Result<CudaToolchain, ToolchainError> {
        Ok(CudaToolchain {
            compiler: self.compiler?,
            devices: self.devices?,
        })
    }
}

/// Check the compiler and the driver with `runner`.
pub fn probe(runner: &impl Runner) -> ToolchainReport {
    let compiler = runner.run(COMPILER, &["--version"]).and_then(|output| {
        parse_compiler(&output).ok_or_else(|| ToolchainError::Unparsable {
            program: COMPILER,
            output: shorten(&output),
        })
    });
    let query = [
        "--query-gpu=driver_version,compute_cap",
        "--format=csv,noheader",
    ];
    let devices = runner
        .run(DRIVER, &query)
        .and_then(|output| parse_devices(&output));
    ToolchainReport { compiler, devices }
}

fn parse_version(text: &str) -> Option<Version> {
    let (major, minor) = text.trim().split_once('.')?;
    let number = |part: &str| {
        // `parse` alone would accept a sign; an empty part fails in `parse`.
        let digits = part.bytes().all(|byte| byte.is_ascii_digit());
        digits.then(|| part.parse().ok()).flatten()
    };
    Some(Version {
        major: number(major)?,
        minor: number(minor)?,
    })
}

/// The release in the output of `nvcc --version`, from its line `Cuda compilation tools, release 12.4, V12.4.131`.
pub fn parse_compiler(output: &str) -> Option<Version> {
    let mut releases = output.lines().filter_map(|line| {
        let rest = line
            .trim()
            .strip_prefix("Cuda compilation tools, release ")?;
        Some(parse_version(rest.split(',').next()?))
    });
    let release = releases.next()?;
    // Two release lines would make the version ambiguous.
    match releases.next() {
        None => release,
        Some(_) => None,
    }
}

/// The driver and the devices in the output of `nvidia-smi`, one line `550.54.14, 8.6` per device.
pub fn parse_devices(output: &str) -> Result<Devices, ToolchainError> {
    let unparsable = || ToolchainError::Unparsable {
        program: DRIVER,
        output: shorten(output),
    };
    let mut driver: Option<&str> = None;
    let mut compute_capabilities = Vec::new();
    for line in output.lines().filter(|line| !line.trim().is_empty()) {
        let (version, capability) = line.split_once(',').ok_or_else(unparsable)?;
        let version = version.trim();
        let valid = !version.is_empty()
            && version
                .split('.')
                .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
        // One machine has one driver.
        if !valid || driver.is_some_and(|first| first != version) {
            return Err(unparsable());
        }
        driver = Some(version);
        compute_capabilities.push(parse_version(capability).ok_or_else(unparsable)?);
    }
    let driver = driver.ok_or(ToolchainError::NoDevice)?.to_string();
    Ok(Devices {
        driver,
        compute_capabilities,
    })
}
