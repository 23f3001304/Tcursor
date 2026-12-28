# src-tauri/src/export/gpu/engine/mod.rs

The GPU engine. One command encoder per frame: upload the pictures and their mips, draw `composite.wgsl` (background, screen panel under the zoom, webcam panel and ring), run the effect passes, lay the two layers over, and pack the result for readback. A frame with looks goes through `looks.md`.

`composite.wgsl` takes the screen and webcam as nv12 planes. It scales luma with a Catmull-Rom kernel that widens when an output pixel covers several texels, reads chroma a quarter texel right to match H.264 siting, and converts to RGB once, with the matrix from the uniforms.

## GpuEngine

```rust
pub struct GpuEngine { /* device, queue, pipelines, pictures, background, fx, overlay, frames, packers, looks */ }
```

State kept between frames. `pictures` are the live screen, outgoing clip, outgoing layout and webcam planes. `frames` are two targets the effect passes swap between, each with its own `Packer`. `looks` is made when the first look comes.

## GpuEngine::new

```rust
pub fn new(ow: u32, oh: u32) -> Option<GpuEngine>
```

Builds the pipelines and targets on the shared device; `None` without one.

## GpuEngine::picture

```rust
fn picture(&mut self, at: usize, dims: (u32, u32))
```

Recreates a picture's planes when its size changes, and drops the bind group.

## GpuEngine::load

```rust
fn load(&mut self, enc: &mut wgpu::CommandEncoder, f: &FrameIn, u: &Uniforms, least: u32, face: Option<u32>)
```

Uploads only what this frame shows: an outgoing picture only while its weight is under 0.999, the webcam only while its panel is visible or a drawing shows it (`face` is how many mip levels that takes), the background only when `bg_rev` changed. Writes the uniforms. The screen pictures get at least `least` mip levels.

## GpuEngine::binding

```rust
fn binding(&self, bg: &wgpu::TextureView, live: &Planes, numbers: &wgpu::Buffer) -> wgpu::BindGroup
```

A composite bind group with another background, live picture or uniform block than the frame's own. Looks use it to draw the window or a still by itself.

## GpuEngine::bindings

```rust
fn bindings(&mut self)
```

Builds the composite bind group if it is missing.

## GpuEngine::compose

```rust
fn compose(&self, enc: &mut wgpu::CommandEncoder, with: &wgpu::BindGroup, onto: &wgpu::TextureView)
```

The `composite.wgsl` pass.

## GpuEngine::older

```rust
fn older(&self, enc: &mut wgpu::CommandEncoder, last: usize, states: &[FxState]) -> usize
```

Runs the effect passes back and forth between the two frames and says which one holds the result.

## GpuEngine::sent

```rust
fn sent(&mut self)
```

Tells the upload lanes that their buffers were sent.

## GpuEngine::render

```rust
fn render(&mut self, f: &FrameIn, want: Pixels) -> anyhow::Result<Rendered>
```

Implements `FrameEngine`; returns `Rendered::Gpu`. The packer is rebuilt when `want` changes. A frame with looks is drawn by `with_looks`. The pointer layer is left out of the last draw when the look's plan draws the hand itself. After the submit it calls `sent`.

## GpuEngine::hold

```rust
fn hold(&mut self, f: &FrameIn) -> anyhow::Result<()>
```

Keeps the picture a change-over leaves (`hold_look`). Nothing to do for a frame without looks.

## bg_rows

```rust
fn bg_rows((ow, oh): (u32, u32)) -> Rows
```

Row shape of the background upload.
