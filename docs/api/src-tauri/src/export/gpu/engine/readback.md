# src-tauri/src/export/gpu/engine/readback.rs

Gets the finished frame back from the card. `pack.wgsl` (entry `nv12` or `bgra`) writes it as tightly packed bytes, so the encoder's pipe takes them as they are. `nv12` is BT.709 limited range with chroma on the left luma column; `color::bgra_to_nv12` is the CPU twin.

## Pending

```rust
pub struct Pending { /* device, mapped, slot, back, bytes */ }
```

A frame still being drawn or mapped. Dropping it returns its buffer.

## Pending::arrived

```rust
fn arrived(&self) -> bool
```

Polls until the buffer is mapped. Never `Maintain::Wait`: it holds the lock `Queue::submit` needs, so the next frame could not be sent while this one is being drawn.

## Pending::read

```rust
pub fn read<T>(mut self, f: impl FnOnce(&[u8]) -> T) -> Result<T>
```

Waits, gives `f` the bytes, and returns the buffer to the ring. Errors if the card dropped the frame.

## Pending::drop

```rust
fn drop(&mut self)
```

Unmaps and returns an unread buffer.

## Packer

```rust
pub struct Packer { /* want, bytes, groups, pipeline, bind, packed, free, back */ }
```

The compute pass for one source picture and one pixel layout, with a ring of 5 readback buffers.

## Packer::new

```rust
pub fn new(device: &wgpu::Device, pic: &wgpu::TextureView, (w, h): (u32, u32), want: Pixels) -> Self
```

Builds the pipeline and ring. Dispatches are split into rows of words so large frames stay within the workgroup limit.

## Packer::want

```rust
pub fn want(&self) -> Pixels
```

The layout this packer writes.

## Packer::submit

```rust
pub fn submit(&self, device: &Arc<wgpu::Device>, queue: &wgpu::Queue, mut enc: wgpu::CommandEncoder) -> Result<Pending>
```

Adds the pack pass and the copy, submits `enc`, and starts mapping.

It blocks until a ring buffer is free, which holds rendering back when the encoder is slower. Whoever holds frames must read or drop them on another thread, or before asking for the next.

## target

```rust
pub fn target(device: &wgpu::Device, dims: (u32, u32)) -> wgpu::TextureView
```

A render target that the packer can read.
