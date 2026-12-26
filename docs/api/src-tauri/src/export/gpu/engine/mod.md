# src-tauri/src/export/gpu/engine/mod.rs

The GPU engine. One command encoder per frame: upload the pictures and their mips, draw `composite.wgsl` (background, screen panel under the zoom, webcam panel and ring), run the effect passes, lay the two layers over, and pack the result for readback.

`composite.wgsl` takes the screen and webcam as nv12 planes. It scales luma with a Catmull-Rom kernel that widens when an output pixel covers several texels, reads chroma a quarter texel right to match H.264 siting, and converts to RGB once, with the matrix from the uniforms.

## GpuEngine

```rust
pub struct GpuEngine { /* device, queue, pipelines, pictures, background, fx, overlay, frames, packers */ }
```

State kept between frames. `pictures` are the live screen, outgoing clip, outgoing layout and webcam planes. `frames` are two targets the effect passes swap between, each with its own `Packer`.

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
fn load(&mut self, enc: &mut wgpu::CommandEncoder, f: &FrameIn, u: &Uniforms)
```

Uploads only what this frame shows: an outgoing picture only while its weight is under 0.999, the webcam only while its panel is visible, the background only when `bg_rev` changed. Writes the uniforms.

## GpuEngine::bindings

```rust
fn bindings(&mut self)
```

Builds the composite bind group if it is missing.

## GpuEngine::render

```rust
fn render(&mut self, f: &FrameIn, want: Pixels) -> anyhow::Result<Rendered>
```

Implements `FrameEngine`; returns `Rendered::Gpu`. The packer is rebuilt when `want` changes. After the submit it tells the upload lanes that their buffers were sent.

## bg_rows

```rust
fn bg_rows((ow, oh): (u32, u32)) -> Rows
```

Row shape of the background upload.
