# src-tauri/src/export/render/words.rs

Everything written on a frame: the hotkey caption, the titles and the spoken caption, drawn into one layer.

## Words

```rust
pub(super) struct Words { key: Option<(String, f32)>, texts: Vec<textlayout::LaidText>, caption: Option<captiondraw::Shown> }
```

What one frame says. Two equal values draw the same pixels, so the layer is redrawn, and sent to the graphics card again, only when this changes.

## Words::is_empty

```rust
fn is_empty(&self) -> bool
```

True when there is nothing to write.

## FrameRenderer::write_words

```rust
pub(super) fn write_words(&mut self, pose: &FramePose)
```

1. The hotkey caption (`hotkeycap::caption_at` with `CAP_MS` at `pose.ev_t`), only when click FX and their captions are on. It reads the raw action log, hence event time.
2. The titles (`textlayout::texts_at` at `pose.out_t`).
3. The spoken caption (`captiondraw::shown_at` at `pose.out_t`). It is left out while the `spoken-words` look is live, which takes the captions' place.

On a change the layer is repainted in that order, so the spoken caption is on top, and the painted box is measured with `layer::used`.
