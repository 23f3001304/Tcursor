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

## Sheet

```rust
struct Sheet { tex, view, bind, rev, full: Option<[u32; 4]> }
```

One layer's texture. `full` is where it has anything in it, which can be more than the layer's own box.

## both

```rust
fn both(a: Option<[u32; 4]>, b: [u32; 4]) -> [u32; 4]
```

The box around two boxes.

## OverlayPass::load

```rust
pub fn load(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, layers: [&Layer; 2], clean: bool)
```

Uploads each non-empty layer's box if `rev` changed. With `clean` nothing is left outside the box, so a look can read the whole sheet as a picture. Without it only the box is valid, which is enough for `draw` and costs less.

## OverlayPass::view

```rust
pub fn view(&self, at: usize) -> Option<&wgpu::TextureView>
```

A layer's texture, if it was made.

## OverlayPass::draw

```rust
pub fn draw(&self, enc: &mut wgpu::CommandEncoder, onto: &wgpu::TextureView, layers: [&Layer; 2], shown: [bool; 2])
```

Draws each loaded, non-empty layer that `shown` allows onto `onto`, scissored to its box.
