//! What every compute pass of the crate needs: buffers, a pipeline, the shape of a dispatch, the reading of results
//! and the conversion of wgpu errors into [`GpuError`].

use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc;
use std::time::Instant;

use wgpu::{
    BindGroupDescriptor, BindGroupEntry, Buffer, BufferDescriptor, BufferUsages, CommandEncoder,
    ComputePassDescriptor, ComputePipeline, ComputePipelineDescriptor, ErrorFilter, MapMode,
    PollType, ShaderModuleDescriptor, ShaderSource,
};

use crate::adapter::{wait, TIMEOUT};
use crate::{AdapterSummary, GpuDevice, GpuError};

/// The workgroups of a dispatch over `items` items, `workgroup` per workgroup, as `(x, y)`.
///
/// One dimension holds at most `max_compute_workgroups_per_dimension` workgroups, so a larger dispatch uses rows of
/// that many workgroups. The items must also fit in one storage binding and one buffer of 8-byte values.
pub fn grid_shape(
    items: usize,
    workgroup: usize,
    adapter: &AdapterSummary,
) -> Result<(u32, u32), GpuError> {
    let per_dimension = adapter.max_compute_workgroups_per_dimension as usize;
    let by_groups = per_dimension
        .saturating_mul(per_dimension)
        .saturating_mul(workgroup);
    let by_binding =
        usize::try_from(adapter.max_storage_buffer_binding_size / 8).unwrap_or(usize::MAX);
    let by_buffer = usize::try_from(adapter.max_buffer_size / 8).unwrap_or(usize::MAX);
    let max_keys = by_groups.min(by_binding).min(by_buffer);
    if items > max_keys || per_dimension == 0 {
        return Err(GpuError::TooLarge {
            keys: items,
            max_keys,
        });
    }
    let groups = items.div_ceil(workgroup).max(1);
    let x = groups.min(per_dimension);
    // Both fit in u32, because they are at most `per_dimension`.
    Ok((x as u32, groups.div_ceil(x) as u32))
}

/// The little-endian bytes of `values`, at least 8 bytes long, because wgpu refuses an empty binding.
pub(crate) fn u64_bytes(values: &[u64]) -> Vec<u8> {
    let mut bytes: Vec<u8> = values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    bytes.resize(bytes.len().max(8), 0);
    bytes
}

/// The little-endian bytes of `values`, at least 16 bytes long, the smallest uniform buffer.
pub(crate) fn u32_bytes(values: &[u32]) -> Vec<u8> {
    let mut bytes: Vec<u8> = values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    bytes.resize(bytes.len().max(16), 0);
    bytes
}

pub(crate) fn words_u64(bytes: &[u8]) -> Vec<u64> {
    bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|word| u64::from_le_bytes(*word))
        .collect()
}

pub(crate) fn words_u32(bytes: &[u8]) -> Vec<u32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|word| u32::from_le_bytes(*word))
        .collect()
}

/// A buffer that holds `bytes`, read and written by shaders and copied back.
pub(crate) fn storage(gpu: &GpuDevice, label: &str, bytes: &[u8]) -> Buffer {
    let buffer = gpu.device.create_buffer(&BufferDescriptor {
        label: Some(label),
        size: bytes.len() as u64,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    gpu.queue.write_buffer(&buffer, 0, bytes);
    gpu.count_upload(bytes.len() as u64);
    buffer
}

/// A uniform buffer that holds `bytes`.
pub(crate) fn uniform(gpu: &GpuDevice, label: &str, bytes: &[u8]) -> Buffer {
    let buffer = gpu.device.create_buffer(&BufferDescriptor {
        label: Some(label),
        size: bytes.len() as u64,
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    gpu.queue.write_buffer(&buffer, 0, bytes);
    gpu.count_upload(bytes.len() as u64);
    buffer
}

/// A shader of one invocation that does nothing, to time a launch alone.
pub(crate) const PIPELINE_CHECK: &str = "@compute @workgroup_size(1) fn main() {}";

/// The compute pipeline of the entry point `main` of `source`, counted in the counters of the device. The shader is
/// compiled each time.
pub(crate) fn pipeline(gpu: &GpuDevice, source: &str) -> ComputePipeline {
    gpu.count_pipeline();
    compile(gpu, source)
}

/// The compute pipeline of the entry point `main` of `source`, not counted: for the timing functions of P10.2.
pub(crate) fn compile(gpu: &GpuDevice, source: &str) -> ComputePipeline {
    let device = &gpu.device;
    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: ShaderSource::Wgsl(source.into()),
    });
    device.create_compute_pipeline(&ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    })
}

/// Record one dispatch of the entry point `main` of `source` over `shape`, with `buffers` at bindings 0, 1, ...
///
/// The shader is compiled and the pipeline made again for each dispatch; P10.2 measures what this costs.
pub(crate) fn dispatch(
    gpu: &GpuDevice,
    encoder: &mut CommandEncoder,
    source: &str,
    buffers: &[&Buffer],
    shape: (u32, u32),
) {
    record_dispatch(gpu, encoder, &pipeline(gpu, source), buffers, shape);
}

/// Record one dispatch of `pipeline` over `shape`, with `buffers` at bindings 0, 1, ...
pub(crate) fn record_dispatch(
    gpu: &GpuDevice,
    encoder: &mut CommandEncoder,
    pipeline: &ComputePipeline,
    buffers: &[&Buffer],
    shape: (u32, u32),
) {
    let bind_group = (!buffers.is_empty()).then(|| {
        let entries: Vec<BindGroupEntry> = buffers
            .iter()
            .enumerate()
            .map(|(binding, buffer)| BindGroupEntry {
                binding: binding as u32,
                resource: buffer.as_entire_binding(),
            })
            .collect();
        gpu.device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &entries,
        })
    });
    let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor::default());
    pass.set_pipeline(pipeline);
    if let Some(bind_group) = &bind_group {
        pass.set_bind_group(0, bind_group, &[]);
    }
    pass.dispatch_workgroups(shape.0, shape.1, 1);
}

/// Wait until the device has finished the work submitted so far.
///
/// wgpu panics in `poll` when the device is lost, for example after the driver reset a context that ran too long;
/// that panic becomes [`GpuError::Check`].
pub(crate) fn wait_idle(gpu: &GpuDevice) -> Result<(), GpuError> {
    let polled = panic::catch_unwind(AssertUnwindSafe(|| {
        gpu.device.poll(PollType::Wait {
            submission_index: None,
            timeout: Some(TIMEOUT),
        })
    }))
    .map_err(|_| GpuError::Check("the device was lost while the GPU ran".to_string()))?;
    polled
        .map(|_| ())
        .map_err(|error| GpuError::Check(error.to_string()))
}

/// Run `record` on a new command encoder, submit it, wait for the GPU and return the bytes of `outputs`.
///
/// wgpu validation and memory errors, and a device lost while the GPU runs, become [`GpuError::Check`] instead of a
/// panic. wgpu still prints the message of its panic on the standard error.
pub(crate) fn run(
    gpu: &GpuDevice,
    record: impl FnOnce(&mut CommandEncoder) -> Vec<Buffer>,
) -> Result<Vec<Vec<u8>>, GpuError> {
    let started = Instant::now();
    let device = &gpu.device;
    let memory = device.push_error_scope(ErrorFilter::OutOfMemory);
    let validation = device.push_error_scope(ErrorFilter::Validation);
    let mut encoder = device.create_command_encoder(&Default::default());
    let outputs = record(&mut encoder);
    let readbacks: Vec<Buffer> = outputs
        .iter()
        .map(|output| {
            let readback = device.create_buffer(&BufferDescriptor {
                label: Some("readback"),
                size: output.size(),
                usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            encoder.copy_buffer_to_buffer(output, 0, &readback, 0, output.size());
            readback
        })
        .collect();
    // Every buffer of the pass and its readbacks are alive here.
    gpu.sample_device_bytes();
    gpu.queue.submit([encoder.finish()]);
    let submitted = Instant::now();
    gpu.count_submission();
    gpu.count_record(submitted - started);
    gpu.count_download(readbacks.iter().map(Buffer::size).sum());
    // The scopes are popped in the reverse order of their push.
    for scope in [validation, memory] {
        if let Some(error) = wait(scope.pop())? {
            return Err(GpuError::Check(error.to_string()));
        }
    }
    let (sender, receiver) = mpsc::channel();
    for (index, readback) in readbacks.iter().enumerate() {
        let sender = sender.clone();
        readback.map_async(MapMode::Read, .., move |result| {
            // The receiver waits below; a send to a dropped receiver changes nothing.
            let _ = sender.send((index, result));
        });
    }
    wait_idle(gpu)?;
    for _ in &readbacks {
        let (_, result) = receiver
            .recv_timeout(TIMEOUT)
            .map_err(|_| GpuError::Timeout)?;
        result.map_err(|error| GpuError::Check(error.to_string()))?;
    }
    let bytes = readbacks
        .iter()
        .map(|readback| {
            let view = readback
                .get_mapped_range(..)
                .map_err(|error| GpuError::Check(error.to_string()))?;
            let bytes = view.to_vec();
            drop(view);
            readback.unmap();
            Ok(bytes)
        })
        .collect();
    gpu.count_wait(submitted.elapsed());
    bytes
}
