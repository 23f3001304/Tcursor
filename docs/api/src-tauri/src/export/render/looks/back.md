# src-tauri/src/export/render/looks/back.rs

For effects that look back, when the film is not drawn from its beginning.

## FrameRenderer::looks_back_at

```rust
pub fn looks_back_at(&self, out_ms: u32) -> Vec<usize>
```

The output frames effects look back at from this moment, in their order. Empty when no effect does, and then nothing is spent.

## FrameRenderer::glance

```rust
pub fn glance(&mut self, pose: &FramePose, shot: Shot) -> anyhow::Result<()>
```

Draws one of them without showing it.

## FrameRenderer::forget_pasts

```rust
pub fn forget_pasts(&mut self)
```

Forgets all kept pictures.
