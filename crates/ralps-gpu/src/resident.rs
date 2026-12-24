//! The keys of a block kept on the device between passes, with their [`Residency`] (P10.1).
//!
//! [`DeviceKeys`] holds the keys in main memory and their ordered encodings in one buffer of the device. Before a pass
//! on the device, it uploads only the keys whose device copy is stale; before the host reads keys, it reads back only
//! the keys whose host copy is stale. It counts every transfer, so that the cost of a sort can be read from it.

use std::ops::Range;

use ralps_core::SortKey;
use wgpu::{Buffer, BufferDescriptor, BufferUsages};

use crate::leaves::LeafPlan;
use crate::residency::{Residency, Side};
use crate::run::{grid_shape, run, words_u64};
use crate::{check_leaves, leaf_capacity, GpuDevice, GpuError};

/// Bytes of one encoding on the device.
const WORD: u64 = 8;

/// The transfers of a [`DeviceKeys`] since it was made.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Transfers {
    /// Bytes written from main memory to the device.
    pub uploaded_bytes: u64,
    /// Bytes read back from the device.
    pub downloaded_bytes: u64,
    /// Writes to the device, one per stale range.
    pub uploads: usize,
    /// Submissions that read keys back, each for every stale range of one request.
    pub readbacks: usize,
    /// Submissions of passes on the device.
    pub passes: usize,
}

/// The keys of a block in main memory and on the device.
pub struct DeviceKeys<'g, K> {
    gpu: &'g GpuDevice,
    host: Vec<K>,
    buffer: Buffer,
    residency: Residency,
    transfers: Transfers,
}

impl<'g, K: SortKey> DeviceKeys<'g, K> {
    /// Keep `keys` for passes on `gpu`. Nothing is uploaded yet. Keys beyond one buffer of the device are
    /// [`GpuError::TooLarge`].
    pub fn new(gpu: &'g GpuDevice, keys: Vec<K>) -> Result<Self, GpuError> {
        grid_shape(keys.len(), 1, &gpu.summary)?;
        let buffer = gpu.device.create_buffer(&BufferDescriptor {
            label: Some("resident keys"),
            // wgpu refuses an empty binding.
            size: (keys.len() as u64 * WORD).max(WORD),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        Ok(Self {
            gpu,
            residency: Residency::on_host(keys.len()),
            host: keys,
            buffer,
            transfers: Transfers::default(),
        })
    }

    pub fn len(&self) -> usize {
        self.host.len()
    }

    pub fn is_empty(&self) -> bool {
        self.host.is_empty()
    }

    pub fn residency(&self) -> &Residency {
        &self.residency
    }

    pub fn transfers(&self) -> Transfers {
        self.transfers
    }

    fn residency_error(error: crate::ResidencyError) -> GpuError {
        GpuError::Check(error.to_string())
    }

    /// Upload the keys of `range` whose device copy is stale.
    pub fn to_device(&mut self, range: Range<usize>) -> Result<(), GpuError> {
        let stale = self
            .residency
            .stale(Side::Device, range)
            .map_err(Self::residency_error)?;
        for part in stale {
            let bytes: Vec<u8> = self.host[part.clone()]
                .iter()
                .flat_map(|key| key.to_ordered().to_le_bytes())
                .collect();
            self.gpu
                .queue
                .write_buffer(&self.buffer, part.start as u64 * WORD, &bytes);
            self.gpu.count_upload(bytes.len() as u64);
            self.residency
                .copied_to(Side::Device, part)
                .map_err(Self::residency_error)?;
            self.transfers.uploaded_bytes += bytes.len() as u64;
            self.transfers.uploads += 1;
        }
        Ok(())
    }

    /// Read back the keys of `range` whose host copy is stale, in one submission.
    pub fn to_host(&mut self, range: Range<usize>) -> Result<(), GpuError> {
        let stale = self
            .residency
            .stale(Side::Host, range)
            .map_err(Self::residency_error)?;
        if stale.is_empty() {
            return Ok(());
        }
        let device = &self.gpu.device;
        let buffer = &self.buffer;
        let outputs = run(self.gpu, |encoder| {
            stale
                .iter()
                .map(|part| {
                    let size = part.len() as u64 * WORD;
                    let staging = device.create_buffer(&BufferDescriptor {
                        label: Some("stale keys"),
                        size,
                        usage: BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
                        mapped_at_creation: false,
                    });
                    encoder.copy_buffer_to_buffer(
                        buffer,
                        part.start as u64 * WORD,
                        &staging,
                        0,
                        size,
                    );
                    staging
                })
                .collect()
        })?;
        for (part, bytes) in stale.into_iter().zip(&outputs) {
            for (key, encoding) in self.host[part.clone()].iter_mut().zip(words_u64(bytes)) {
                *key = K::from_ordered(encoding);
            }
            self.residency
                .copied_to(Side::Host, part)
                .map_err(Self::residency_error)?;
            self.transfers.downloaded_bytes += bytes.len() as u64;
        }
        self.transfers.readbacks += 1;
        Ok(())
    }

    /// The keys of `range`, read back first where the host copy is stale.
    pub fn host(&mut self, range: Range<usize>) -> Result<&[K], GpuError> {
        self.to_host(range.clone())?;
        Ok(&self.host[range])
    }

    /// The keys of `range` for writing in main memory: their device copy becomes stale.
    pub fn host_mut(&mut self, range: Range<usize>) -> Result<&mut [K], GpuError> {
        self.to_host(range.clone())?;
        self.residency
            .written(Side::Host, range.clone())
            .map_err(Self::residency_error)?;
        Ok(&mut self.host[range])
    }

    /// Sort each leaf on the device, as `device_sort_leaves` does, without reading the keys back. Only the stale keys
    /// of the leaves are uploaded first; afterwards the host copy of the leaves is stale. After an error, the
    /// residency of the leaves is unchanged.
    pub fn sort_leaves(&mut self, leaves: &[Range<usize>]) -> Result<(), GpuError> {
        check_leaves(self.len(), leaves, leaf_capacity(&self.gpu.summary))?;
        let Some(plan) = LeafPlan::new(self.gpu, self.len(), leaves)? else {
            return Ok(());
        };
        let leaves: Vec<&Range<usize>> = leaves.iter().filter(|leaf| leaf.len() > 1).collect();
        for leaf in &leaves {
            self.to_device((*leaf).clone())?;
        }
        let (gpu, buffer) = (self.gpu, &self.buffer);
        run(gpu, |encoder| {
            plan.record(gpu, encoder, buffer);
            Vec::new()
        })?;
        self.transfers.passes += 1;
        for leaf in leaves {
            self.residency
                .written(Side::Device, leaf.clone())
                .map_err(Self::residency_error)?;
        }
        Ok(())
    }

    /// The keys, read back first where the host copy is stale.
    pub fn into_keys(mut self) -> Result<Vec<K>, GpuError> {
        self.to_host(0..self.len())?;
        Ok(self.host)
    }
}
