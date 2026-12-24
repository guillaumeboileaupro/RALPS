# Device memory and scratch of the GPU sort (P10.3)

## Result

`DeviceMemoryPlan::new(keys, config, adapter)` bounds the bytes that one `device_sort` allocates on the device. It
does so before anything is allocated, and refuses with `GpuError::TooLarge` a sort whose keys, counts or grid
boundaries do not fit in one binding of the adapter. `DeviceMemoryPlan::check(available)` refuses with `GpuError::OutOfMemory` a plan
larger than the bytes available.

On the Intel UHD Graphics and on llvmpipe, for every input tested, the device memory measured by the allocator
stayed within the plan. At 1,000,003 keys, the sort used 55 to 76 % of the plan:

| Input (1,000,003 keys, Intel UHD) | Used bytes | Bytes per key | Share of the plan |
|---|---:|---:|---:|
| uniform u64 | 60,028,148 | 60.0 | 71 % |
| 256 adjacent u64 | 58,011,176 | 58.0 | 69 % |
| f64 with NaN payloads | 64,062,248 | 64.1 | 76 % |
| i32 in -500..500 | 61,178,536 | 61.2 | 73 % |
| constant f32 | 18,625,528 | 18.6 | 22 % |

The plan is 84,185,872 bytes, 84 bytes per key. Raw output, with 5,000 and 100,000 keys and the llvmpipe runs:
[p10-3-gpu-memory.txt](../validation/p10-3-gpu-memory.txt).

## Model

There is no VRAM on an integrated GPU. Its buffers take main memory, and so do the staging copies that
`Queue::write_buffer` makes of them until the submission. Each pass of `device_sort` allocates its buffers, runs
once and frees them, so the plan is the largest pass:
- The bounds, the histogram, the scatter and the leaf sort are planned for a node of every key.
- A node has at most `max(max_union_cells(config), 2^8 + 1)` cells and at most `MAX_SCATTER_BINS` bins.
- A leaf has at least two keys.
- A buffer the processor writes counts twice (the buffer and its staging copy), plus `ALLOCATION_SLACK` (128) bytes.
  A buffer read back adds its readback buffer and the slack. Every buffer has at least 16 bytes.

The scatter dominates. It writes the keys (8 bytes per key), two u32 per key and the output (8 bytes per key), and it
reads back the output. That is 56 bytes per key, plus 16 bytes for each bin in each tile of 2,048 keys. With the
default 3,577 cells, that adds 28 bytes per key. A uniform sort uses fewer bins than the bound, so it reaches 60 bytes
per key. A constant input stops after the bounds, at 18.6 bytes per key.

The allocator adds at most 64 bytes to a buffer on both adapters, and counts the staging copies exactly. A probe of
buffers of 4 bytes to 1 MiB showed this; its code was not kept, and `gpu_memory` checks the result.

## Measurement

- `GpuDevice::allocated_device_bytes` reads `total_allocated_bytes` from the allocator report of wgpu. Vulkan always
  gives one.
- `run` samples it just before each submission, when every buffer of the pass and its readbacks are alive.
  `GpuDevice::peak_device_bytes` keeps the largest sample, and `reset_peak_device_bytes` starts again from the bytes
  allocated now.
- Allocations between two submissions are only seen at the next submission. wgpu frees the buffers of a pass after
  it, and the test checks that no bytes are left after the sort.

## Checks

- `tests/memory_contract.rs` (no GPU) checks that the plan:
  - lies between a lower bound of the scatter (the key buffers, the counts, the first level of the scan, the grid and
    the slack) and that bound plus 512 KiB and the other levels;
  - grows with the keys;
  - refuses keys beyond one binding (16 Mi keys at 128 MiB);
  - refuses counts beyond one binding while the keys fit (12 Mi keys at 128 MiB);
  - refuses a grid of 20,000,000 intervals at 128 MiB even for 5,000 keys (found by the review of PR #75);
  - refuses `usize::MAX` keys without overflowing;
  - plans for the radix cells when the grid has fewer cells, and counts the smallest buffers of an empty sort.

  It also checks the boundary of `check` and its message.
- 13 of 14 mutants of `memory.rs` are killed, and so is the mutant that disables the check of the largest buffer. The survivor sets the 16-byte minimum to 0. It changes the plan by
  about 1 KB, below the slack.
- `tests/gpu_memory.rs`, ignored by default, runs on both adapters. On 5,000, 100,000 and 1,000,003 keys
  (200,003 on llvmpipe), for the five inputs above, it checks that:
  - the sort is correct;
  - the measured peak stays within the plan;
  - the sort leaves no bytes allocated;
  - the uniform input uses more than half the plan at the largest size.
- The earlier GPU tests pass on both adapters at the same commit.

## Limits

- The plan covers device memory only. The processor also keeps its copy of the keys, their encodings and the
  readbacks; on an integrated GPU they share main memory with the device. The `gpu` programs of `ralps-bench` still
  keep their reserve of 256 bytes per key.
- wgpu cannot report the memory budget of the adapter (`VK_EXT_memory_budget`) without unsafe code, which the
  workspace forbids. The bytes available are the caller's to give. wgpu's `MemoryBudgetThresholds` could refuse an
  allocation near that budget; it is not enabled.
- `device_sort` does not check the plan itself. Routing (P10.4) will choose between the GPU and the CPU with it.
- Not tested: a discrete GPU with its own VRAM, and CUDA.
