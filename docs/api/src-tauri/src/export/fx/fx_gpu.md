# src-tauri/src/export/fx/fx_gpu.rs

The FX shader pass (spotlight, click effects, video FX, lens, masks, grade). `FxPass` records it into any encoder and is what `GpuEngine` uses; `GpuFx` wraps it to process one BGRA buffer.

**The shader is TWO files compiled as one module.** `fx_gpu_pipeline::build_pipeline` (its own file since the split) builds the WGSL source as `concat!(include_str!("fx.wgsl"), <newline>, include_str!("fx_clicks.wgsl"))`: `fx.wgsl` holds the uniform struct `FxU`, the bindings, the `FX_*`/`SP_*`/`VF_*` ids, the vertex stage, the noise/nebula helpers, the shockwave UV warp + chromatic dispersion (which must happen before the texture sample) and the spotlight/video-FX blending; `fx_clicks.wgsl` holds the shared click timing (`fx_ease`, `fx_alpha`), the small coverage helpers and one function, `clicks(base, px, oh, style, n) -> vec3<f32>`, which `fs_main` calls last. *Why split:* the click styles are the half that changes, and they are readable on their own once the frame-wide effects are not interleaved with them. *Why this order is safe:* WGSL resolves module-scope declarations out of order, so `fs_main` calling `clicks()` (and the shockwave block calling `fx_ease`) from the half appended after it is legal; the GPU tests below compile the real module, so a violation fails the suite rather than shipping.

Selected automatically by `select_fx` when a wgpu adapter is available; falls through to `CpuFx` otherwise - and falls back to it per frame if a readback ever fails (see `GpuFx::apply`). Its tests live in the sibling `fx_gpu_tests.rs`, the house convention for every module here.

## FxPass

```rust
pub struct FxPass { /* device, queue, sampler, bind_layout, pipeline, mask, blank */ }
```

The pipeline and its cached lens mask. `mask` holds the last uploaded `lens::LensMask` with its key: a frame draws one cursor, so one entry is enough. `blank` is a 1x1 texture bound when there is no lens, so the layout never changes. A poisoned mask lock is recovered, because this also runs on a command thread for the preview.

## FxPass::new

```rust
pub fn new(device: &Arc<wgpu::Device>, queue: &Arc<wgpu::Queue>) -> FxPass
```

Builds the pipeline and sampler on the given device.

## FxPass::encode

```rust
pub fn encode(&self, enc: &mut wgpu::CommandEncoder, on: &wgpu::TextureView, to: &wgpu::TextureView, (ow, oh): (u32, u32), state: &FxState)
```

Records one full-screen pass that reads `on` and writes `to` with the effects of `state`. `build_fx_u` packs the uniform; the lens mask is uploaded when its key changes.

## GpuFx

```rust
pub struct GpuFx { /* pass, frame, frame_view, done, packer */ }
```

An `FxPass` with its own input texture, target and readback for one output size.

### Used by

- `src-tauri/src/export/fx/fx_state.rs` - `select_fx`.

## GpuFx::new

```rust
pub fn new(ow: u32, oh: u32) -> Option<GpuFx>
```

`None` without a device (`gpu::shared_device`).

## GpuFx::run

```rust
fn run(&self, out: &mut [u8], ow: u32, oh: u32, state: &FxState) -> anyhow::Result<()>
```

Uploads `out`, encodes the pass, reads it back through a `Packer` and copies it into `out`. On an error `out` is untouched.

## GpuFx::apply

```rust
fn apply(&self, out: &mut [u8], ow: u32, oh: u32, state: &FxState)
```

Implements `FxRenderer::apply`. If `run` fails it warns once and applies the same state with `CpuFx` to the unchanged `out`; it never panics.

### Behaviors

These tests skip on a machine with no wgpu adapter (`GpuFx::new` returns `None`) - and say so on stderr, so `cargo test fx -- --nocapture` distinguishes "green because it passed" from "green because it never ran". Where an adapter exists they are the CPU-to-GPU parity harness, since the shader is the reference look for `fxdraw.rs`.

- `spotlight_dims_corner_more_than_center` - the shader's own smoke test: a `Classic` spotlight leaves the centre brighter than the corner.
- `cpu_spotlight_dim_matches_the_shader_at_probe_points` - `CpuFx` and `GpuFx` render the same `Classic` spotlight within ±3/255 at five probe points spanning the lit core, the feather band, and the fully dimmed corners. Pins the feather curve and the dim compositing formula against drift in either direction.
- `cpu_click_ring_gains_match_the_shader` - for Neon, Shockwave, Ripple, Glow and Pulse, at progress 0.05, 0.5 and 0.8, the *total light added over the base frame* agrees between the two paths within 20%. *Why total added light rather than per-pixel equality:* ring geometry is identical but sub-pixel antialiasing is not, so a sum is tight enough to catch a wrong additive gain (it was the guard that caught Shockwave at `0.7` where the shader uses `0.5`) without being brittle about edge pixels. *Why three progress points:* one point pins the gains, three pin the shared easing too - a `clickdraw.rs` that forgot `ease_out` would still match at a single sample but not across the curve. *Why Particles is excluded:* the GPU's `sin` approximation moves individual sparks (see `clickdraw.md`).
- `the_impact_flash_is_brightest_at_the_click_and_gone_by_p_0_2` - the shared white impact flash, probed on the shader itself at the hit pixel with a black tint on Particles (a style that only ever ADDS the tint, so a black one contributes nothing and the flash is the only thing moving): blown out at p=0, already fading at p=0.10, and back to the untouched base frame by p=0.20.
- `the_mask_and_grade_stages_agree_between_the_gpu_and_the_cpu` - the only test that reads a PIXEL out of `mask_fx` or `grade_fx`. A colour ramp goes through two states in turn: a Highlight mask at `dim = 0.6` (a centred 64x64 rect on a 128x128 frame) under the Noir grade, and the same Highlight under Cinematic. Every channel of every pixel must agree with `CpuFx` within the same ±3/255 the spotlight test uses. *Why it pins the ORDER and not just the two stages:* swapping `mask_fx` and `grade_fx` in `fs_main` leaves the whole suite green otherwise, and it moves the Highlight case 26 of 255 - the dim multiplies a graded pixel instead of the grade taking a dimmed one. *Why the mask is always a Highlight:* it is the only kind the shader draws. Blur and Pixelate left the effects pass when they moved onto the recording (`mask/veil.md`), and the approximation the shader's 13-tap disc used to have against the CPU's box passes left with them, so nothing in the mask stage needs a looser tolerance than the grade does.

### Implementation

1. Upload `out` as a fresh `TEXTURE_BINDING | COPY_DST` texture (`fxframe`) via `create_texture_with_data`. *Why per-frame:* the composited frame changes every frame; reusing a persistent upload texture would require staging and mapping overhead with no net benefit.*
2. Call `build_fx_u(state, ow, oh)` to pack `FxState` into an `FxU`, then upload it as a `UNIFORM` buffer.
3. Build a fresh `BindGroup` with the frame texture view at binding 0, sampler at 1, uniform buffer at 2.
4. Begin a command encoder; open a render pass clearing `out_view` to black, set the pipeline and bind group, draw 3 vertices (full-screen triangle - no vertex buffer required).
5. Encode `copy_texture_to_buffer` from `out_tex` into `readback` using the padded layout.
6. Submit the encoder and call `device.poll(Maintain::Wait)` to synchronize. *Why synchronous:* the composite stage must have the result in `out` before handing the frame to the encoder.*
7. Map `readback` for reading. For each of the `oh` rows, copy `ow * 4` bytes, skipping the `padded_bpr - ow*4` padding bytes, into `out`. *Why strip padding:* wgpu row-alignment padding must not appear in the raw frame written to the encoder.*
8. Unmap `readback`.

### Behaviors worth knowing

- `spotlight_dims_corner_more_than_center` - with a centered spotlight at `(32, 32)` on a 64x64 frame, the corner pixel is darker than the center pixel, confirming the GPU path is active and the readback is correctly unpadded. Test is skipped with `return` when no adapter is available.
