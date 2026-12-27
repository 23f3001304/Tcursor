# src-tauri/src/export/gpu/cpu/mod.rs

The software engine, used when there is no GPU device.

## CpuEngine

```rust
pub struct CpuEngine { /* dims, clip, span */ }
```

The output size and the two buffers dissolves are blended into.

## CpuEngine::new

```rust
pub fn new(ow: u32, oh: u32) -> Self
```

An engine for an `ow x oh` output.

## CpuEngine::render

```rust
fn render(&mut self, f: &FrameIn, want: Pixels) -> anyhow::Result<Rendered>
```

Implements `FrameEngine`; always returns `Rendered::Ready`.

1. Blend the outgoing clip and then the outgoing layout under the live screen (nv12), and convert to BGRA with the screen's matrix.
2. If the frame would be the recording unchanged (same size as the output, whole source, no zoom, no webcam, full opaque square screen panel without a ring), use it as is. Otherwise draw the screen panel on the background and resample the zoom crop to the output.
3. Draw the webcam panel, cropped by `cover_rect`. It is not zoomed.
4. Apply each effect pass with `CpuFx`, then the ones that lie over looks (`looks.after`), then blend the two layers. The looks themselves are not drawn.
5. Convert to nv12 (BT.709) when asked.
