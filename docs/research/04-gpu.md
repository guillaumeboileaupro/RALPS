# GPU and hybrid implementation

CUDA block histograms, reduction, exclusive scans, coalesced scatter and ordered leaf sorts. Avoid hot-bin atomics through privatization where feasible. Compare device-resident orchestration against host metadata scheduling. Route only when estimated GPU compute plus launch, synchronization and transfer costs beat CPU cost. Account for VRAM and scratch; batch or fall back when capacity is insufficient. Compare CUB and Onesweep where available. CPU and GPU must preserve identical total ordering and input bits. No device validation has occurred.
