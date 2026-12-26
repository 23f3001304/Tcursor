# src-tauri/src/export/gpu/engine/planes.rs

The luma and chroma textures of one nv12 picture, with mips the shader can scale from.

## Mipper

```rust
pub struct Mipper { /* layout, sampler, y, c */ }
```

The pipelines of `mip.wgsl` for `R8Unorm` and `Rg8Unorm`. One bilinear read at the centre of a 2 by 2 block is its mean.

## Mipper::new

```rust
pub fn new(device: &wgpu::Device) -> Self
```

Builds both pipelines.

## Plane

```rust
struct Plane { tex, all, levels, steps }
```

One texture with a view and a bind group per mip level.

## Plane::new

```rust
fn new(device: &wgpu::Device, m: &Mipper, (w, h): (u32, u32), format: wgpu::TextureFormat) -> Self
```

A texture with a full mip chain.

## Plane::halve

```rust
fn halve(&self, enc: &mut wgpu::CommandEncoder, pipe: &wgpu::RenderPipeline, used: u32)
```

Fills levels `1..used`. Levels the frame will not read are skipped.

## Planes

```rust
pub struct Planes { /* dims, y, c, lane */ }
```

Both planes of one picture and their upload lane.

## rows

```rust
fn rows((w, h): (u32, u32)) -> [Rows; 2]
```

Row shapes of the Y and UV planes.

## Planes::new

```rust
pub fn new(device: &Arc<wgpu::Device>, m: &Mipper, (w, h): (u32, u32)) -> Self
```

Textures and lane for a `w x h` picture.

## Planes::dims

```rust
pub fn dims(&self) -> (u32, u32)
```

The picture size.

## Planes::views

```rust
pub fn views(&self) -> [&wgpu::TextureView; 2]
```

Views of all levels, Y then UV.

## Planes::load

```rust
pub fn load(&mut self, enc: &mut wgpu::CommandEncoder, m: &Mipper, px: &[u8], levels: u32)
```

Uploads `px` and builds `levels` mips. A buffer shorter than `w * h * 3 / 2` is ignored.

## Planes::sent

```rust
pub fn sent(&mut self)
```

See `Lane::sent`.
