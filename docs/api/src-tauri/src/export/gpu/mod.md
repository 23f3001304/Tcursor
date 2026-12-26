# src-tauri/src/export/gpu/mod.rs

Module list of the frame compositors. `frame` holds the contract both engines implement, `engine` is the wgpu one, `cpu` the software fallback, `device` the shared wgpu device and builders, `layer` a drawn overlay, `pool` recycled byte buffers, and `stage` (test builds only) the fixtures the engine tests draw on. `align_up`, `gpu_available`, `shared_device` and `FORMAT` are re-exported from `device`.

The WGSL shaders are in `gpu/shaders/`: `composite.wgsl` and `mip.wgsl` (`engine/mod.md`, `engine/planes.md`), `overlay.wgsl` (`engine/overlay.md`) and `pack.wgsl` (`engine/readback.md`).
