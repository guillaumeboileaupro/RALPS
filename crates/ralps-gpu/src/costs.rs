//! The cost of a transfer and of a submission on the device (P10.2).
//!
//! [`LinearCost`] is a fixed time plus a time per byte, fitted by least squares on the median time of each size. The
//! `time_*` functions measure one operation on the device, from the call to the end of the GPU work, so that the
//! fixed part includes the submission and the wait.

use std::fmt;
use std::time::Instant;

use wgpu::{Buffer, BufferDescriptor, BufferUsages, ComputePipeline, MapMode};

use crate::run::{compile, record_dispatch, wait_idle, PIPELINE_CHECK};
use crate::{GpuDevice, GpuError};

/// Why [`LinearCost::fit`] gives no model.
#[derive(Debug, Clone, PartialEq)]
pub enum CostError {
    /// Fewer than two distinct sizes: a line needs two.
    TooFewSizes { sizes: usize },
    /// The time does not grow with the size, so a transfer model does not describe the samples.
    NonPositiveSlope { ns_per_byte: f64 },
}

impl fmt::Display for CostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewSizes { sizes } => write!(f, "{sizes} distinct sizes, at least 2 needed"),
            Self::NonPositiveSlope { ns_per_byte } => {
                write!(
                    f,
                    "the time does not grow with the size: {ns_per_byte} ns per byte"
                )
            }
        }
    }
}

impl std::error::Error for CostError {}

/// A fixed time plus a time per byte.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinearCost {
    pub fixed_ns: f64,
    pub ns_per_byte: f64,
}

/// The median of a nonempty list.
fn median(values: &mut [u64]) -> f64 {
    values.sort_unstable();
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[middle - 1] as f64 + values[middle] as f64) / 2.0
    } else {
        values[middle] as f64
    }
}

impl LinearCost {
    /// Fit `(bytes, ns)` samples: the least-squares line through the median time of each size, so that a few slow
    /// repetitions do not move it.
    pub fn fit(samples: &[(u64, u64)]) -> Result<Self, CostError> {
        let mut sizes: Vec<u64> = samples.iter().map(|&(bytes, _)| bytes).collect();
        sizes.sort_unstable();
        sizes.dedup();
        if sizes.len() < 2 {
            return Err(CostError::TooFewSizes { sizes: sizes.len() });
        }
        let points: Vec<(f64, f64)> = sizes
            .iter()
            .map(|&size| {
                let mut times: Vec<u64> = samples
                    .iter()
                    .filter(|&&(bytes, _)| bytes == size)
                    .map(|&(_, ns)| ns)
                    .collect();
                (size as f64, median(&mut times))
            })
            .collect();
        let count = points.len() as f64;
        let mean_x = points.iter().map(|point| point.0).sum::<f64>() / count;
        let mean_y = points.iter().map(|point| point.1).sum::<f64>() / count;
        let covariance: f64 = points
            .iter()
            .map(|&(x, y)| (x - mean_x) * (y - mean_y))
            .sum();
        let variance: f64 = points.iter().map(|&(x, _)| (x - mean_x).powi(2)).sum();
        let ns_per_byte = covariance / variance;
        if ns_per_byte.is_nan() || ns_per_byte <= 0.0 {
            return Err(CostError::NonPositiveSlope { ns_per_byte });
        }
        Ok(Self {
            fixed_ns: mean_y - ns_per_byte * mean_x,
            ns_per_byte,
        })
    }

    /// The estimated time of `bytes` bytes, in nanoseconds.
    pub fn estimate(&self, bytes: u64) -> f64 {
        self.fixed_ns + self.ns_per_byte * bytes as f64
    }

    /// The estimated time of `bytes` bytes given as a float, so that a size beyond `u64` does not overflow.
    pub fn estimate_bytes(&self, bytes: f64) -> f64 {
        self.fixed_ns + self.ns_per_byte * bytes
    }

    /// Bytes per second of the size-dependent part.
    pub fn bytes_per_second(&self) -> f64 {
        1e9 / self.ns_per_byte
    }
}

fn buffer(gpu: &GpuDevice, bytes: u64, usage: BufferUsages) -> Buffer {
    gpu.device.create_buffer(&BufferDescriptor {
        label: Some("cost"),
        size: bytes,
        usage,
        mapped_at_creation: false,
    })
}

/// `bytes` rounded up to a multiple of 8 and to at least 8, or [`GpuError::TooLarge`], in u64 words, when one buffer
/// of the device cannot hold them.
fn transfer_bytes(gpu: &GpuDevice, bytes: u64) -> Result<u64, GpuError> {
    let words = bytes.div_ceil(8).max(1);
    let max_words = gpu.device.limits().max_buffer_size / 8;
    if words > max_words {
        return Err(GpuError::TooLarge {
            keys: usize::try_from(words).unwrap_or(usize::MAX),
            max_keys: usize::try_from(max_words).unwrap_or(usize::MAX),
        });
    }
    Ok(words * 8)
}

/// Time the upload of `bytes` bytes, rounded up to a multiple of 8 and to at least 8: the write, one submission and
/// the wait for the device. More bytes than one buffer holds is [`GpuError::TooLarge`], in u64 words.
pub fn time_upload(gpu: &GpuDevice, bytes: u64) -> Result<u64, GpuError> {
    let bytes = transfer_bytes(gpu, bytes)?;
    let target = buffer(gpu, bytes, BufferUsages::STORAGE | BufferUsages::COPY_DST);
    let data = vec![0x5a_u8; bytes as usize];
    wait_idle(gpu)?;
    let start = Instant::now();
    gpu.queue.write_buffer(&target, 0, &data);
    gpu.queue.submit([]);
    wait_idle(gpu)?;
    Ok(start.elapsed().as_nanos() as u64)
}

/// Time the readback of `bytes` bytes, rounded up to a multiple of 8 and to at least 8, of a buffer already on the
/// device: the copy, one submission, the mapping and the copy into main memory. More bytes than one buffer holds is
/// [`GpuError::TooLarge`], in u64 words.
pub fn time_download(gpu: &GpuDevice, bytes: u64) -> Result<u64, GpuError> {
    let bytes = transfer_bytes(gpu, bytes)?;
    let source = buffer(
        gpu,
        bytes,
        BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
    );
    gpu.queue
        .write_buffer(&source, 0, &vec![0xa5_u8; bytes as usize]);
    let readback = buffer(gpu, bytes, BufferUsages::MAP_READ | BufferUsages::COPY_DST);
    gpu.queue.submit([]);
    wait_idle(gpu)?;
    let start = Instant::now();
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(&source, 0, &readback, 0, bytes);
    gpu.queue.submit([encoder.finish()]);
    let (sender, receiver) = std::sync::mpsc::channel();
    readback.map_async(MapMode::Read, .., move |result| {
        let _ = sender.send(result);
    });
    wait_idle(gpu)?;
    receiver
        .recv()
        .map_err(|_| GpuError::Timeout)?
        .map_err(|error| GpuError::Check(error.to_string()))?;
    let view = readback
        .get_mapped_range(..)
        .map_err(|error| GpuError::Check(error.to_string()))?;
    let copy = view.to_vec();
    drop(view);
    readback.unmap();
    let elapsed = start.elapsed().as_nanos() as u64;
    if copy.iter().any(|&byte| byte != 0xa5) {
        return Err(GpuError::Check(
            "the readback differs from the buffer".to_string(),
        ));
    }
    Ok(elapsed)
}

/// A pipeline of one workgroup that does nothing, made once for [`time_launch`].
pub struct LaunchPipeline {
    pipeline: ComputePipeline,
}

impl LaunchPipeline {
    pub fn new(gpu: &GpuDevice) -> Self {
        Self {
            pipeline: compile(gpu, PIPELINE_CHECK),
        }
    }
}

/// Time one dispatch of an existing pipeline: the encoding, one submission and the wait.
pub fn time_launch(gpu: &GpuDevice, launch: &LaunchPipeline) -> Result<u64, GpuError> {
    wait_idle(gpu)?;
    let start = Instant::now();
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&launch.pipeline);
        pass.dispatch_workgroups(1, 1, 1);
    }
    gpu.queue.submit([encoder.finish()]);
    wait_idle(gpu)?;
    Ok(start.elapsed().as_nanos() as u64)
}

/// Time one dispatch as the passes of the crate record it: the shader module and the pipeline are made again for each
/// dispatch, then one submission and the wait.
pub fn time_pass_dispatch(gpu: &GpuDevice) -> Result<u64, GpuError> {
    wait_idle(gpu)?;
    let start = Instant::now();
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    record_dispatch(
        gpu,
        &mut encoder,
        &compile(gpu, PIPELINE_CHECK),
        &[],
        (1, 1),
    );
    gpu.queue.submit([encoder.finish()]);
    wait_idle(gpu)?;
    Ok(start.elapsed().as_nanos() as u64)
}
