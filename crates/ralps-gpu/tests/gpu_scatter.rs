//! Compares the prefix sums and the scatter computed on real Vulkan adapters with a sequential sum and
//! `ralps_core::scatter` (P09.4). These tests need a GPU or llvmpipe, so they are ignored by default: run them with
//! `cargo test -p ralps-gpu --test gpu_scatter -- --ignored --test-threads=1`.

use ralps_core::{
    scatter, BlockGrid, Bounds, ContractViolation, Histogram, Partition, SortConfig, SortKey,
    SortParameters, WorkerOffsets,
};
use ralps_gpu::{
    device_exclusive_scan, device_scatter, open, vulkan_adapters, AdapterKind, AdapterSummary,
    GpuDevice, GpuError, Requirement, MAX_SCATTER_BINS, SCATTER_TILE, TILES_PER_DISPATCH,
};

fn config() -> SortConfig {
    SortParameters {
        grid_intervals: 64,
        small_node_keys: 64,
        chunk_keys: 4_096,
        max_depth: 4,
    }
    .validate()
    .unwrap()
}

/// 64 random bits per value, from a linear congruential sequence.
fn bits(count: usize, seed: u64) -> Vec<u64> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            state ^ (state >> 29)
        })
        .collect()
}

/// The exclusive prefix sums of `values` modulo 2^64, one after the other.
fn sequential_scan(values: &[u64]) -> Vec<u64> {
    let mut sum = 0_u64;
    values
        .iter()
        .map(|&value| {
            let before = sum;
            sum = sum.wrapping_add(value);
            before
        })
        .collect()
}

fn assert_scan(gpu: &GpuDevice, values: &[u64]) {
    let sums = device_exclusive_scan(gpu, values).unwrap();
    assert!(
        sums == sequential_scan(values),
        "{} values: the GPU sums differ",
        values.len()
    );
}

/// Sizes around one, two and three levels of 256, small values, values that wrap and zeros.
fn assert_scans(gpu: &GpuDevice) {
    for count in [0, 1, 255, 256, 257, 65_535, 65_536, 65_537, 300_001] {
        let small: Vec<u64> = bits(count, 1)
            .into_iter()
            .map(|bits| bits % 1_000)
            .collect();
        assert_scan(gpu, &small);
    }
    assert_scan(gpu, &bits(70_001, 2));
    assert_scan(gpu, &vec![u64::MAX; 1_000]);
    assert_scan(gpu, &vec![0; 513]);
}

/// The scatter of the processor: one chunk, so one worker, in the order of the keys.
fn processor_scatter<K: SortKey>(grid: &BlockGrid<K>, partition: &Partition, keys: &[K]) -> Vec<K> {
    let offsets =
        WorkerOffsets::new(partition.bin_count(), &[partition.counts()], &[keys.len()]).unwrap();
    let bin_of =
        |key: K| -> Result<usize, ContractViolation> { partition.bin_of_cell(grid.cell_of(key)?) };
    let mut output = keys.to_vec();
    scatter(&[keys], &offsets, bin_of, &mut output).unwrap();
    output
}

fn bits_of<K: SortKey>(keys: &[K]) -> Vec<u64> {
    // The ordered encoding is a bijection of the bits, so equal encodings are equal bits.
    keys.iter().map(|key| key.to_ordered()).collect()
}

/// The GPU scatter equals the processor scatter for one bin per cell, for groups of cells and for one bin.
fn assert_matches<K: SortKey>(gpu: &GpuDevice, keys: &[K]) {
    let grid = BlockGrid::union(&Bounds::of(keys), &config());
    let counts = Histogram::count(&grid, keys).unwrap().counts().to_vec();
    let every_seventh: Vec<usize> = (0..counts.len()).step_by(7).collect();
    let mut partitions = vec![
        Partition::cells(&counts),
        Partition::from_first_cells(&counts, &every_seventh).unwrap(),
    ];
    if !counts.is_empty() {
        partitions.push(Partition::from_first_cells(&counts, &[0]).unwrap());
    }
    for partition in &partitions {
        let output = device_scatter(gpu, &grid, partition, keys).unwrap();
        let expected = processor_scatter(&grid, partition, keys);
        assert!(
            bits_of(&output) == bits_of(&expected),
            "{} keys in {} bins: the GPU order differs",
            keys.len(),
            partition.bin_count()
        );
    }
}

/// Random keys of every region, sizes around the tiles, equal keys and one key.
fn assert_type<K: SortKey>(gpu: &GpuDevice, key: impl Fn(u64) -> K) {
    let sizes = [
        1,
        255,
        257,
        SCATTER_TILE - 1,
        SCATTER_TILE,
        SCATTER_TILE + 1,
        100_003,
    ];
    for (seed, count) in sizes.into_iter().enumerate() {
        let keys: Vec<K> = bits(count, seed as u64).into_iter().map(&key).collect();
        assert_matches(gpu, &keys);
    }
    // One hot bin across every round and tile.
    let equal = vec![key(0x8000_0000_0000_0001); 5_000];
    assert_matches(gpu, &equal);
    assert_matches::<K>(gpu, &[]);
}

fn assert_scatters(gpu: &GpuDevice) {
    assert_type(gpu, |bits| bits);
    assert_type(gpu, |bits| bits as u32);
    assert_type(gpu, |bits| bits as i64);
    assert_type(gpu, |bits| bits as i32);
    // Random bits give NaNs, infinities, zeros and subnormals of both signs.
    assert_type(gpu, f64::from_bits);
    assert_type(gpu, |bits| f32::from_bits(bits as u32));

    // Few distinct keys in random order: the stable order is visible in the payload bits of the NaNs.
    let nans: Vec<f64> = bits(10_000, 9)
        .into_iter()
        .map(|bits| f64::from_bits(0x7ff8_0000_0000_0000 | (bits & 0xff)))
        .collect();
    assert_matches(gpu, &nans);

    // More tiles than one rank dispatch holds: two dispatches.
    assert_matches(gpu, &bits(TILES_PER_DISPATCH * SCATTER_TILE + 1, 8));
}

fn assert_errors(gpu: &GpuDevice) {
    let keys = [10_u64, 20, 30];
    let grid = BlockGrid::union(&Bounds::of(&keys[..2]), &config());
    let counts = Histogram::count(&grid, &keys[..2])
        .unwrap()
        .counts()
        .to_vec();
    let partition = Partition::cells(&counts);
    assert_eq!(
        device_scatter(gpu, &grid, &partition, &keys),
        Err(GpuError::KeyOutsideBounds)
    );
    let short = Partition::cells(&counts[1..]);
    assert_eq!(
        device_scatter(gpu, &grid, &short, &keys[..2]),
        Err(GpuError::PartitionMismatch)
    );
    let many = Partition::cells(&vec![0; MAX_SCATTER_BINS + 1]);
    assert_eq!(
        device_scatter(gpu, &grid, &many, &keys[..2]),
        Err(GpuError::TooManyBins {
            bins: MAX_SCATTER_BINS + 1,
            max_bins: MAX_SCATTER_BINS
        })
    );
    let no_cell = BlockGrid::union(&Bounds::<u64>::EMPTY, &config());
    assert_eq!(
        device_scatter(gpu, &no_cell, &Partition::cells(&[]), &keys),
        Err(GpuError::KeyOutsideBounds)
    );
    // The device still works after the errors.
    assert_matches(gpu, &keys);
}

#[test]
#[ignore = "needs a GPU"]
fn the_hardware_adapter_scans_and_scatters_like_the_processor() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let gpu = open(&adapters, Requirement::Hardware).unwrap();
    assert_scans(&gpu);
    assert_scatters(&gpu);
    assert_errors(&gpu);

    // More workgroups than one dimension allows: two rows of workgroups for the scan and the place pass.
    let per_dimension = gpu.summary.max_compute_workgroups_per_dimension as usize;
    let values: Vec<u64> = bits(per_dimension * 256 + 1, 7);
    assert_scan(&gpu, &values);
    assert_matches(&gpu, &values);
}

#[test]
#[ignore = "needs llvmpipe"]
fn the_software_adapter_scans_and_scatters_like_the_processor() {
    let (_instance, adapters) = vulkan_adapters().unwrap();
    let software: Vec<_> = adapters
        .into_iter()
        .filter(|adapter| AdapterSummary::of_adapter(adapter).kind == AdapterKind::Software)
        .collect();
    let gpu = open(&software, Requirement::AnyAdapter).unwrap();
    assert_scans(&gpu);
    assert_scatters(&gpu);
    assert_errors(&gpu);
}
