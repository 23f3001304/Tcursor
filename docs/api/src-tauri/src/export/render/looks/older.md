# src-tauri/src/export/render/looks/older.rs

The clip's own effects (clicks, spotlight, highlights) placed a second time on the window's own picture, for looks that show the window.

## FrameRenderer::fx_on_window

```rust
pub(super) fn fx_on_window(&mut self, pose: &FramePose, stills: usize) -> Vec<FxState>
```

The effects as they lie on the window's picture (`window_dims`). The pointer position is moved into that picture, and sizes that are fixed in the finished frame, like the pointer's, shrink by as much as the zoom enlarges them.
