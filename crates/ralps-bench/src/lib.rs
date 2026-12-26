//! Input generators, manifests, baselines and raw results.
//!
//! No other crate may depend on this one. It currently contains the seeded generators: uniform,
//! log-uniform, normal, lognormal, exponential, Pareto, Zipf, multimodal, duplicates, constant and
//! clusters. The keys of any generator can be arranged in ascending or descending order.
//!
//! [`InputSpec`] describes an input completely. It builds an [`Input`], which has the keys, their
//! SHA-256 and the line that records them in a manifest.
//!
//! [`measure`] times the sorts of one input. The program `worker_scaling` uses it and writes the raw times.
//! [`time_recursion`] and [`time_kernels`] time the parts of the recursion on one thread, for the program
//! `scalar_profile`.
//!
//! With the `gpu` feature, the program `gpu_baselines` compares the GPU sort with the CPU sorts (P09.7). It runs only
//! when [`gpu_run_fits`] says the system keeps enough memory.
//!
//! [`run_cell`] runs one sorter on one input and checks it with [`check_output`], for the program
//! `correctness_matrix` (P11.1).
//!
//! [`host_run_fits`] and [`matrix_workers`] plan the sizes and numbers of workers of the program `scaling_matrix`
//! (P11.2).
//!
//! [`ablation_sort`] runs one recursion with one grid variant, and [`time_ablation`] times the variants beside the
//! standard sort and RALPS for the program `ablation_matrix` (P11.3).

mod ablation;
mod cache;
mod correctness;
mod error;
mod hardware;
mod host_memory;
mod input;
mod key;
mod math;
mod matrix_plan;
mod mixture;
mod normal;
mod order;
mod profile;
mod random;
mod scaling;
mod sha256;
mod skewed;
mod uncertainty;
mod uniform;

pub use ablation::{
    ablation_sort, prefix_bits, time_ablation, AblationConfig, AblationError, AblationMeasurement,
    AblationSorter, AblationStats, GridVariant, SAMPLE_KEYS_PER_CELL,
};
pub use cache::{time_memory_passes, MemoryPasses};
pub use correctness::{check_output, matrix_distributions, run_cell, CellFailure, MATRIX_ORDERS};
pub use error::GeneratorError;
pub use hardware::{
    cpu_list_len, json_string, missing_fields, parse_size, peak_resident_bytes, read_caches,
    read_drm_cards, read_energy, reset_peak_resident, top_level_fields, BuildInfo, Cache,
    CpuTopology, DrmCard, RawTiming, Reading, BUILD, RAW_TIMING_FIELDS,
};
pub use host_memory::{available_bytes, gpu_run_fits, GPU_BYTES_PER_KEY, GPU_RESERVE_BYTES};
pub use input::{hash_keys, Distribution, Input, InputSpec, Order};
pub use key::GeneratedKey;
pub use matrix_plan::{
    host_bytes_needed, host_bytes_per_key_byte, host_run_fits, matrix_workers, speedup, NotRun,
    HOST_BYTES_PER_KEY_BYTE, HOST_BYTES_PER_KEY_BYTE_ONE_ARENA, HOST_RESERVE_BYTES, MATRIX_WORKERS,
};
pub use mixture::{clusters, constant, duplicates, multimodal, Mode};
pub use normal::{log_normal, normal};
pub use order::{ascending, descending};
pub use profile::{time_kernels, time_recursion, Kernels, RecursionProfile};
pub use scaling::{
    measure, quartiles, time_root_split, Measurement, RootSplit, ScalingError, Sorter,
};
pub use skewed::{exponential, pareto, zipf};
pub use uncertainty::{
    median_interval, speedup_interval, MedianInterval, SpeedupInterval, UncertaintyError, Verdict,
    BOOTSTRAP_RESAMPLES, CONFIDENCE,
};
pub use uniform::{log_uniform, uniform};
