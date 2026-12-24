//! Choice of a wgpu adapter over Vulkan, and a check that its shaders compute with u64 (P09.2).
//!
//! The sort keys are u64 in the shaders, so an adapter is usable only with the feature `SHADER_INT64`. A software
//! adapter such as llvmpipe gives CI or simulated evidence, never a hardware result: [`Requirement::Hardware`]
//! refuses it, and an adapter of unknown type too.

use std::fmt;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

use wgpu::{
    Adapter, Backends, BufferDescriptor, BufferUsages, ComputePassDescriptor,
    ComputePipelineDescriptor, Device, DeviceDescriptor, DeviceType, Features, Instance,
    InstanceDescriptor, MapMode, PollType, Queue, ShaderModuleDescriptor, ShaderSource,
};

/// What a wgpu adapter is, from the type its driver reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterKind {
    Discrete,
    Integrated,
    Virtual,
    /// The GPU is emulated on the processor, such as llvmpipe.
    Software,
    /// The driver gives no type.
    Unknown,
}

impl AdapterKind {
    fn of(device_type: DeviceType) -> Self {
        match device_type {
            DeviceType::DiscreteGpu => Self::Discrete,
            DeviceType::IntegratedGpu => Self::Integrated,
            DeviceType::VirtualGpu => Self::Virtual,
            DeviceType::Cpu => Self::Software,
            DeviceType::Other => Self::Unknown,
        }
    }

    /// A result on this adapter is a hardware result.
    pub fn is_hardware(self) -> bool {
        matches!(self, Self::Discrete | Self::Integrated | Self::Virtual)
    }

    /// The order of preference, smallest first.
    fn rank(self) -> u8 {
        match self {
            Self::Discrete => 0,
            Self::Integrated => 1,
            Self::Virtual => 2,
            Self::Unknown => 3,
            Self::Software => 4,
        }
    }
}

/// What the sort needs to know of an adapter. It holds no bus address or other identifier of the machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterSummary {
    pub name: String,
    pub kind: AdapterKind,
    pub driver: String,
    pub driver_info: String,
    pub shader_int64: bool,
    /// The largest storage buffer that one binding of a shader can see, in bytes.
    pub max_storage_buffer_binding_size: u64,
    pub max_buffer_size: u64,
    pub max_compute_workgroup_storage_size: u32,
    pub max_compute_invocations_per_workgroup: u32,
}

impl AdapterSummary {
    /// The summary of a wgpu adapter.
    pub fn of_adapter(adapter: &Adapter) -> Self {
        let info = adapter.get_info();
        let limits = adapter.limits();
        Self {
            name: info.name,
            kind: AdapterKind::of(info.device_type),
            driver: info.driver,
            driver_info: info.driver_info,
            shader_int64: adapter.features().contains(Features::SHADER_INT64),
            max_storage_buffer_binding_size: limits.max_storage_buffer_binding_size,
            max_buffer_size: limits.max_buffer_size,
            max_compute_workgroup_storage_size: limits.max_compute_workgroup_storage_size,
            max_compute_invocations_per_workgroup: limits.max_compute_invocations_per_workgroup,
        }
    }
}

/// Which adapters may be chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Requirement {
    /// Only a discrete, integrated or virtual GPU: the result is a hardware result.
    Hardware,
    /// Any adapter, a software one included, as in CI.
    AnyAdapter,
}

/// Why no adapter can be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterError {
    /// Vulkan lists no adapter.
    NoAdapter,
    /// No adapter has `SHADER_INT64`. Holds the names of the adapters.
    NoInt64 { adapters: Vec<String> },
    /// Only software adapters or adapters of unknown type have `SHADER_INT64`. Holds their names.
    NoHardware { others: Vec<String> },
    /// The device could not be opened on the chosen adapter.
    Device(String),
    /// The GPU did not answer in time.
    Timeout,
    /// The u64 check on the GPU gave a wrong value or failed.
    Check(String),
}

impl fmt::Display for AdapterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAdapter => write!(f, "Vulkan lists no adapter"),
            Self::NoInt64 { adapters } => {
                write!(f, "no adapter has SHADER_INT64: {}", adapters.join(", "))
            }
            Self::NoHardware { others } => {
                write!(
                    f,
                    "only software or unknown adapters have SHADER_INT64: {}",
                    others.join(", ")
                )
            }
            Self::Device(message) => write!(f, "the device could not be opened: {message}"),
            Self::Timeout => write!(f, "the GPU did not answer in time"),
            Self::Check(message) => write!(f, "the u64 check failed: {message}"),
        }
    }
}

impl std::error::Error for AdapterError {}

/// The index of the adapter to use: one with `SHADER_INT64` that `requirement` allows, discrete first, then
/// integrated, virtual, of unknown type and software, and the first listed among equals.
pub fn choose(
    adapters: &[AdapterSummary],
    requirement: Requirement,
) -> Result<usize, AdapterError> {
    if adapters.is_empty() {
        return Err(AdapterError::NoAdapter);
    }
    let names = |keep: &dyn Fn(&AdapterSummary) -> bool| {
        adapters
            .iter()
            .filter(|adapter| keep(adapter))
            .map(|adapter| adapter.name.clone())
            .collect::<Vec<_>>()
    };
    let allowed = |adapter: &AdapterSummary| match requirement {
        Requirement::Hardware => adapter.kind.is_hardware(),
        Requirement::AnyAdapter => true,
    };
    let best = adapters
        .iter()
        .enumerate()
        .filter(|(_, adapter)| adapter.shader_int64 && allowed(adapter))
        .min_by_key(|(index, adapter)| (adapter.kind.rank(), *index));
    match best {
        Some((index, _)) => Ok(index),
        None if adapters.iter().any(|adapter| adapter.shader_int64) => {
            Err(AdapterError::NoHardware {
                others: names(&|adapter| adapter.shader_int64),
            })
        }
        None => Err(AdapterError::NoInt64 {
            adapters: names(&|_| true),
        }),
    }
}

/// The longest wait for the GPU or the driver.
const TIMEOUT: Duration = Duration::from_secs(10);

/// Wait for a future of wgpu. On Vulkan they are ready at once, so the waker is never used.
fn wait<T>(future: impl Future<Output = T>) -> Result<T, AdapterError> {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    let start = Instant::now();
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return Ok(value);
        }
        if start.elapsed() > TIMEOUT {
            return Err(AdapterError::Timeout);
        }
        std::thread::yield_now();
    }
}

/// Every Vulkan adapter of the machine.
pub fn vulkan_adapters() -> Result<(Instance, Vec<Adapter>), AdapterError> {
    let instance = Instance::new(InstanceDescriptor {
        backends: Backends::VULKAN,
        ..InstanceDescriptor::new_without_display_handle()
    });
    let adapters = wait(instance.enumerate_adapters(Backends::VULKAN))?;
    Ok((instance, adapters))
}

/// A device with `SHADER_INT64` and all the limits of its adapter.
pub struct GpuDevice {
    pub summary: AdapterSummary,
    pub device: Device,
    pub queue: Queue,
}

/// Open the device of the adapter that [`choose`] picks among `adapters`.
pub fn open(adapters: &[Adapter], requirement: Requirement) -> Result<GpuDevice, AdapterError> {
    let summaries: Vec<AdapterSummary> = adapters.iter().map(AdapterSummary::of_adapter).collect();
    let index = choose(&summaries, requirement)?;
    let adapter = &adapters[index];
    let descriptor = DeviceDescriptor {
        label: Some("ralps"),
        required_features: Features::SHADER_INT64,
        required_limits: adapter.limits(),
        ..Default::default()
    };
    let (device, queue) = wait(adapter.request_device(&descriptor))?
        .map_err(|error| AdapterError::Device(error.to_string()))?;
    Ok(GpuDevice {
        summary: summaries[index].clone(),
        device,
        queue,
    })
}

/// Keys whose sum with 1 needs all 64 bits: a carry out of the low 32 bits, the largest value and its wrap to 0.
pub const CHECK_KEYS: [u64; 6] = [
    0,
    1,
    0xFFFF_FFFF,
    0x1_0000_0000,
    0x8000_0000_0000_0000,
    u64::MAX,
];

const CHECK_SHADER: &str = "
@group(0) @binding(0) var<storage, read_write> keys: array<u64>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x < arrayLength(&keys)) {
        keys[id.x] = keys[id.x] + u64(1u);
    }
}
";

/// Add 1 to each key on the GPU, with u64 arithmetic, and read the keys back.
pub fn add_one(gpu: &GpuDevice, keys: &[u64]) -> Result<Vec<u64>, AdapterError> {
    let check = |message: &str| AdapterError::Check(message.to_string());
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let bytes: Vec<u8> = keys.iter().flat_map(|key| key.to_le_bytes()).collect();
    let size = bytes.len() as u64;
    let groups = u32::try_from(keys.len().div_ceil(64)).map_err(|_| check("too many keys"))?;
    let device = &gpu.device;
    let storage = device.create_buffer(&BufferDescriptor {
        label: Some("keys"),
        size,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = device.create_buffer(&BufferDescriptor {
        label: Some("readback"),
        size,
        usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    gpu.queue.write_buffer(&storage, 0, &bytes);

    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: Some("add_one"),
        source: ShaderSource::Wgsl(CHECK_SHADER.into()),
    });
    let pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
        label: Some("add_one"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("keys"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: storage.as_entire_binding(),
        }],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(groups, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&storage, 0, &readback, 0, size);
    gpu.queue.submit([encoder.finish()]);

    let (sender, receiver) = std::sync::mpsc::channel();
    readback.map_async(MapMode::Read, .., move |result| {
        // The receiver waits below; a send to a dropped receiver changes nothing.
        let _ = sender.send(result);
    });
    device
        .poll(PollType::Wait {
            submission_index: None,
            timeout: Some(TIMEOUT),
        })
        .map_err(|error| AdapterError::Check(error.to_string()))?;
    receiver
        .recv_timeout(TIMEOUT)
        .map_err(|_| AdapterError::Timeout)?
        .map_err(|error| AdapterError::Check(error.to_string()))?;
    let view = readback
        .get_mapped_range(..)
        .map_err(|error| AdapterError::Check(error.to_string()))?;
    // The buffer holds whole u64 values, so nothing remains after the chunks.
    let (words, _) = view.as_chunks::<8>();
    let values = words.iter().map(|word| u64::from_le_bytes(*word)).collect();
    drop(view);
    readback.unmap();
    Ok(values)
}

/// Run [`add_one`] on [`CHECK_KEYS`] and compare with the same sums on the processor.
pub fn check_int64(gpu: &GpuDevice) -> Result<(), AdapterError> {
    let values = add_one(gpu, &CHECK_KEYS)?;
    let expected: Vec<u64> = CHECK_KEYS.iter().map(|key| key.wrapping_add(1)).collect();
    if values == expected {
        Ok(())
    } else {
        Err(AdapterError::Check(format!(
            "expected {expected:x?}, got {values:x?}"
        )))
    }
}
