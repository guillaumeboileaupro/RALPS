//! Choice of a wgpu adapter over Vulkan, and a check that its shaders compute with u64 (P09.2).
//!
//! The sort keys are u64 in the shaders, so an adapter is usable only with the feature `SHADER_INT64`. A software
//! adapter such as llvmpipe gives CI or simulated evidence, never a hardware result: [`Requirement::Hardware`]
//! refuses it, and an adapter of unknown type too.

use std::fmt;
use std::future::Future;
use std::pin::pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

use wgpu::{
    Adapter, Backends, BufferDescriptor, BufferUsages, ComputePassDescriptor,
    ComputePipelineDescriptor, Device, DeviceDescriptor, DeviceType, ErrorFilter, Features,
    Instance, InstanceDescriptor, MapMode, PollType, Queue, ShaderModuleDescriptor, ShaderSource,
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
    pub max_compute_workgroups_per_dimension: u32,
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
            max_compute_workgroups_per_dimension: limits.max_compute_workgroups_per_dimension,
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
pub enum GpuError {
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
    /// The keys do not fit in one dispatch or one buffer of the device. Holds the largest number that fits.
    TooLarge { keys: usize, max_keys: usize },
    /// A key is outside the bounds of the grid it is counted on, so no histogram is returned.
    KeyOutsideBounds,
    /// The partition of a scatter does not group the cells of its grid.
    PartitionMismatch,
    /// The partition of a scatter has more bins than the shared memory of a tile holds.
    TooManyBins { bins: usize, max_bins: usize },
    /// The leaves to sort are not in ascending order, overlap or end past the keys.
    InvalidLeaves,
    /// A leaf has more keys than the shared memory of a workgroup holds.
    LeafTooLarge { keys: usize, max_keys: usize },
    /// The device memory that a sort needs exceeds the bytes available to it (P10.3).
    OutOfMemory { needed: u64, available: u64 },
    /// The u64 check on the GPU gave a wrong value, or wgpu reported an error.
    Check(String),
}

impl fmt::Display for GpuError {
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
            Self::TooLarge { keys, max_keys } => {
                write!(
                    f,
                    "{keys} keys do not fit in one dispatch of the device, at most {max_keys}"
                )
            }
            Self::KeyOutsideBounds => write!(f, "a key is outside the bounds of the grid"),
            Self::PartitionMismatch => {
                write!(f, "the partition does not group the cells of the grid")
            }
            Self::TooManyBins { bins, max_bins } => {
                write!(
                    f,
                    "{bins} bins do not fit in one scatter, at most {max_bins}"
                )
            }
            Self::InvalidLeaves => write!(f, "the leaves overlap, descend or end past the keys"),
            Self::LeafTooLarge { keys, max_keys } => write!(
                f,
                "a leaf of {keys} keys does not fit in shared memory, at most {max_keys}"
            ),
            Self::OutOfMemory { needed, available } => write!(
                f,
                "the sort needs {needed} bytes of device memory, {available} are available"
            ),
            Self::Check(message) => write!(f, "the GPU failed: {message}"),
        }
    }
}

impl std::error::Error for GpuError {}

/// The index of the adapter to use: one with `SHADER_INT64` that `requirement` allows, discrete first, then
/// integrated, virtual, of unknown type and software, and the first listed among equals.
pub fn choose(adapters: &[AdapterSummary], requirement: Requirement) -> Result<usize, GpuError> {
    if adapters.is_empty() {
        return Err(GpuError::NoAdapter);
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
        None if adapters.iter().any(|adapter| adapter.shader_int64) => Err(GpuError::NoHardware {
            others: names(&|adapter| adapter.shader_int64),
        }),
        None => Err(GpuError::NoInt64 {
            adapters: names(&|_| true),
        }),
    }
}

/// The longest wait for the GPU or the driver.
pub(crate) const TIMEOUT: Duration = Duration::from_secs(10);

/// Wait for a future of wgpu. On Vulkan they are ready at once, so the waker is never used.
pub(crate) fn wait<T>(future: impl Future<Output = T>) -> Result<T, GpuError> {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    let start = Instant::now();
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return Ok(value);
        }
        if start.elapsed() > TIMEOUT {
            return Err(GpuError::Timeout);
        }
        std::thread::yield_now();
    }
}

/// Every Vulkan adapter of the machine.
pub fn vulkan_adapters() -> Result<(Instance, Vec<Adapter>), GpuError> {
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
    counters: Counters,
}

/// What the passes of the crate asked of the device since it was opened (P10.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeviceCounters {
    /// Command buffers submitted by the passes, one per pass.
    pub submissions: u64,
    /// Shaders compiled into pipelines.
    pub pipelines: u64,
    /// Bytes written to the device.
    pub uploaded_bytes: u64,
    /// Bytes read back from the device.
    pub downloaded_bytes: u64,
    /// Nanoseconds the host spent building and submitting the passes.
    pub record_ns: u64,
    /// Nanoseconds the host waited for the device to finish the passes and map the results.
    pub wait_ns: u64,
}

#[derive(Default)]
struct Counters {
    submissions: AtomicU64,
    pipelines: AtomicU64,
    uploaded_bytes: AtomicU64,
    downloaded_bytes: AtomicU64,
    record_ns: AtomicU64,
    wait_ns: AtomicU64,
    peak_device_bytes: AtomicU64,
}

impl GpuDevice {
    /// The counters of the passes. The `time_*` functions of P10.2 are not counted.
    pub fn counters(&self) -> DeviceCounters {
        let read = |counter: &AtomicU64| counter.load(Ordering::Relaxed);
        DeviceCounters {
            submissions: read(&self.counters.submissions),
            pipelines: read(&self.counters.pipelines),
            uploaded_bytes: read(&self.counters.uploaded_bytes),
            downloaded_bytes: read(&self.counters.downloaded_bytes),
            record_ns: read(&self.counters.record_ns),
            wait_ns: read(&self.counters.wait_ns),
        }
    }

    pub(crate) fn count_submission(&self) {
        self.counters.submissions.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn count_pipeline(&self) {
        self.counters.pipelines.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn count_upload(&self, bytes: u64) {
        self.counters
            .uploaded_bytes
            .fetch_add(bytes, Ordering::Relaxed);
    }

    pub(crate) fn count_download(&self, bytes: u64) {
        self.counters
            .downloaded_bytes
            .fetch_add(bytes, Ordering::Relaxed);
    }

    /// The most bytes allocated on the device that a pass of the crate has seen when it submitted its work, since
    /// the device was opened or since [`Self::reset_peak_device_bytes`] (P10.3). `None` when the backend gives no
    /// allocator report.
    pub fn peak_device_bytes(&self) -> Option<u64> {
        self.device.generate_allocator_report()?;
        Some(self.counters.peak_device_bytes.load(Ordering::Relaxed))
    }

    /// Start a new [`Self::peak_device_bytes`] from the bytes allocated now.
    pub fn reset_peak_device_bytes(&self) {
        let now = self.allocated_device_bytes().unwrap_or(0);
        self.counters
            .peak_device_bytes
            .store(now, Ordering::Relaxed);
    }

    /// The bytes allocated on the device now, from the allocator report of the backend.
    pub fn allocated_device_bytes(&self) -> Option<u64> {
        self.device
            .generate_allocator_report()
            .map(|report| report.total_allocated_bytes)
    }

    pub(crate) fn sample_device_bytes(&self) {
        if let Some(bytes) = self.allocated_device_bytes() {
            self.counters
                .peak_device_bytes
                .fetch_max(bytes, Ordering::Relaxed);
        }
    }

    pub(crate) fn count_record(&self, elapsed: Duration) {
        let nanos = u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX);
        self.counters.record_ns.fetch_add(nanos, Ordering::Relaxed);
    }

    pub(crate) fn count_wait(&self, elapsed: Duration) {
        let nanos = u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX);
        self.counters.wait_ns.fetch_add(nanos, Ordering::Relaxed);
    }
}

impl DeviceCounters {
    /// The counts from `earlier` to `self`.
    pub fn since(self, earlier: Self) -> Self {
        Self {
            submissions: self.submissions - earlier.submissions,
            pipelines: self.pipelines - earlier.pipelines,
            uploaded_bytes: self.uploaded_bytes - earlier.uploaded_bytes,
            downloaded_bytes: self.downloaded_bytes - earlier.downloaded_bytes,
            record_ns: self.record_ns - earlier.record_ns,
            wait_ns: self.wait_ns - earlier.wait_ns,
        }
    }
}

/// Open the device of the adapter that [`choose`] picks among `adapters`.
pub fn open(adapters: &[Adapter], requirement: Requirement) -> Result<GpuDevice, GpuError> {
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
        .map_err(|error| GpuError::Device(error.to_string()))?;
    Ok(GpuDevice {
        summary: summaries[index].clone(),
        device,
        queue,
        counters: Counters::default(),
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

/// The invocations of one workgroup of the check shader.
pub const CHECK_WORKGROUP: usize = 64;

/// The workgroups and the bytes of one dispatch of the check shader over `keys` keys on `adapter`. The keys must fit
/// in the workgroups of one dimension, in one storage binding and in one buffer.
pub fn dispatch_size(keys: usize, adapter: &AdapterSummary) -> Result<(u32, u64), GpuError> {
    let by_groups =
        (adapter.max_compute_workgroups_per_dimension as usize).saturating_mul(CHECK_WORKGROUP);
    let by_binding =
        usize::try_from(adapter.max_storage_buffer_binding_size / 8).unwrap_or(usize::MAX);
    let by_buffer = usize::try_from(adapter.max_buffer_size / 8).unwrap_or(usize::MAX);
    let max_keys = by_groups.min(by_binding).min(by_buffer);
    if keys > max_keys {
        return Err(GpuError::TooLarge { keys, max_keys });
    }
    // Both fit, since `keys` is at most the workgroups of a u32 times 64 and the bytes of a u64 buffer.
    let groups = keys.div_ceil(CHECK_WORKGROUP) as u32;
    Ok((groups, keys as u64 * 8))
}

/// Add 1 to each key on the GPU, with u64 arithmetic, and read the keys back. Keys that do not fit in one dispatch
/// are an error, and so is any validation or memory error of wgpu, instead of a panic.
pub fn add_one(gpu: &GpuDevice, keys: &[u64]) -> Result<Vec<u64>, GpuError> {
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let (groups, size) = dispatch_size(keys.len(), &gpu.summary)?;
    let bytes: Vec<u8> = keys.iter().flat_map(|key| key.to_le_bytes()).collect();
    let device = &gpu.device;
    let memory = device.push_error_scope(ErrorFilter::OutOfMemory);
    let validation = device.push_error_scope(ErrorFilter::Validation);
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
    // The scopes are popped in the reverse order of their push.
    for scope in [validation, memory] {
        if let Some(error) = wait(scope.pop())? {
            return Err(GpuError::Check(error.to_string()));
        }
    }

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
        .map_err(|error| GpuError::Check(error.to_string()))?;
    receiver
        .recv_timeout(TIMEOUT)
        .map_err(|_| GpuError::Timeout)?
        .map_err(|error| GpuError::Check(error.to_string()))?;
    let view = readback
        .get_mapped_range(..)
        .map_err(|error| GpuError::Check(error.to_string()))?;
    // The buffer holds whole u64 values, so nothing remains after the chunks.
    let (words, _) = view.as_chunks::<8>();
    let values = words.iter().map(|word| u64::from_le_bytes(*word)).collect();
    drop(view);
    readback.unmap();
    Ok(values)
}

/// Run [`add_one`] on [`CHECK_KEYS`] and compare with the same sums on the processor.
pub fn check_int64(gpu: &GpuDevice) -> Result<(), GpuError> {
    let values = add_one(gpu, &CHECK_KEYS)?;
    let expected: Vec<u64> = CHECK_KEYS.iter().map(|key| key.wrapping_add(1)).collect();
    if values == expected {
        Ok(())
    } else {
        Err(GpuError::Check(format!(
            "expected {expected:x?}, got {values:x?}"
        )))
    }
}
