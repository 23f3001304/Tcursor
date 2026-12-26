# src-tauri/src/export/gpu/engine/lane.rs

Uploads through a few mapped buffers that are written over and over. A fresh buffer for every picture, which `Queue::write_texture` does, costs more than the copy itself.

## Rows

```rust
pub struct Rows { pub bytes: u32, pub count: u32, pub px_bytes: u32 }
```

Shape of one plane: bytes of picture per row, number of rows, bytes per pixel.

## Lane

```rust
pub struct Lane { /* device, free, back, made, size, used */ }
```

The recycled upload buffers of one set of planes.

## Lane::new

```rust
pub fn new(device: &Arc<wgpu::Device>, planes: &[Rows]) -> Self
```

A lane whose buffers hold all of `planes`, rows padded to wgpu's copy alignment.

## Lane::take

```rust
fn take(&mut self) -> Arc<wgpu::Buffer>
```

A free buffer, or a new one. After `MOST` (6) buffers it polls for up to two seconds for one to come back; if none does the card has lost one and a new one is made. It polls and never uses `Maintain::Wait`, which would hold up the thread that reads finished pictures.

## Lane::send

```rust
pub fn send(&mut self, enc: &mut wgpu::CommandEncoder, planes: &[(&wgpu::Texture, &[u8], Rows)])
```

Copies the planes into a buffer (in parallel) and records the buffer-to-texture copies.

## Lane::sent

```rust
pub fn sent(&mut self)
```

Maps the used buffer again so it returns to the lane. Call it once the encoder given to `send` is submitted: mapping earlier fails the submission, and never calling it leaks the buffer.

## copy

```rust
fn copy(to: &mut [u8], wide: usize, from: &[u8], tight: usize)
```

Copies tight rows into padded rows.

## Rows::stride

```rust
fn stride(&self) -> u64
```

`bytes` rounded up to the copy alignment.
