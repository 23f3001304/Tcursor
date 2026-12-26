# src-tauri/src/export/gpu/engine/overlay.rs

Lays the drawn layers over the finished frame with `overlay.wgsl`: one premultiplied blend per layer, scissored to the layer's painted box.

## OverlayPass

```rust
pub struct OverlayPass { /* layout, pipeline, dims, sheets */ }
```

One texture per layer, with the layer revision it holds.

## OverlayPass::new

```rust
pub fn new(device: &wgpu::Device, dims: (u32, u32)) -> Self
```

Builds the pipeline. Textures are made on first use.

## OverlayPass::draw

```rust
pub fn draw(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, enc: &mut wgpu::CommandEncoder, onto: &wgpu::TextureView, layers: [&Layer; 2])
```

For each non-empty layer: upload its box if `rev` changed, then draw it onto `onto`.
