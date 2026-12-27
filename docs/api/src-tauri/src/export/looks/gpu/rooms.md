# src-tauri/src/export/looks/gpu/rooms.rs

The textures the passes work in. They are kept and used again, so a frame makes no new ones once warm.

## Reg

```rust
pub struct Reg { pub all: TextureView, pub one: Vec<TextureView>, .. }
```

A picture with its smaller copies, up to eight levels, which shaders use for blur.

## Reg::new

```rust
pub fn new(device: &wgpu::Device, p: &Pipes, s: &wgpu::Sampler, (w, h): (u32, u32), format: wgpu::TextureFormat) -> Reg
```

A picture of this size and format. The sheet of words uses one too.

## Reg::shrink

```rust
pub fn shrink(&self, enc: &mut wgpu::CommandEncoder, p: &mut Pipes)
```

Fills the smaller copies from the full one. Call it after drawing into level 0.

## StillKey

```rust
pub type StillKey = ((u32, u64), RectF);
```

Which moment a window layer holds, which version of it, and the part of the recording it shows.

## Window

```rust
pub struct Window { pub dims: (u32, u32), pub all: TextureView, pub stills: Vec<StillKey>, .. }
```

The recorded window as layers of one texture: how it is now, then the stills.

## Window::shrink

```rust
pub fn shrink(&self, device: &wgpu::Device, enc: &mut wgpu::CommandEncoder, p: &mut Pipes, s: &wgpu::Sampler, layer: usize)
```

Builds all smaller levels of one layer.

## Rooms

```rust
pub struct Rooms { .. }
```

The pool of `Reg`s, and the textures for shapes, which are made on first use.

## Rooms::take

```rust
pub fn take(&mut self, p: &Pipes, s: &wgpu::Sampler) -> Reg
```

A spare picture, or a new one. Give it back with `give`.

## Rooms::space

```rust
pub fn space(&mut self, p: &Pipes, s: &wgpu::Sampler) -> (&Reg, &[TextureView; 2])
```

The shadow picture at a quarter of the size, and the colour and depth textures shapes are drawn in.

## Window::new

```rust
pub fn new(device: &wgpu::Device, (w, h): (u32, u32), layers: u32) -> Window
```

An empty window picture with this many layers.

## Window::layers

```rust
pub fn layers(&self) -> usize
```

The number of layers.

## Window::top

```rust
pub fn top(&self, layer: usize) -> &TextureView
```

The full size level of one layer, to draw into.

## Rooms::new

```rust
pub fn new(device: &Arc<wgpu::Device>, dims: (u32, u32)) -> Rooms
```

An empty pool for pictures of `dims` pixels.

## Rooms::give

```rust
pub fn give(&mut self, r: Reg)
```

Returns a picture to the pool.
