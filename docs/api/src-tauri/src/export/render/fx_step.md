# src-tauri/src/export/render/fx_step.rs

The effect passes and the pointer layer of one frame.

## FrameRenderer::fx_passes

```rust
pub(super) fn fx_passes(&mut self, pose: &FramePose) -> Vec<FxState>
```

1. When click FX are enabled, `fx_state::fx_state_at` builds spotlight, clicks and video FX. Effect regions are sampled at `pose.out_t`, the raw click and hold streams at `pose.ev_t`.
2. `fx_masks::masks_at` projects the Highlight rectangles. It takes `coordmap::full_src(sw, sh)`, not `scene.src`: a mask's fractions are of the whole recorded canvas, so it stays put when a display switch changes what is shown.
3. `lenses` places the glass cursor's lens.
4. `fx_state::passes` turns these and `self.grade` into the passes (`fx_state.md`).

Blur and Pixelate are not here: they are applied to the recording in `render_at`.

## FrameRenderer::captured_pointer

```rust
fn captured_pointer(&self) -> bool
```

True when the live cursor style is System and the recording has a cursor layer (`captured::draws_captured`).

## FrameRenderer::inset_w

```rust
fn inset_w(&self) -> f32
```

Width of the full inset region, the reference for cursor size.

## FrameRenderer::lenses

```rust
fn lenses(&self, pose: &FramePose) -> Option<crate::export::fx::fx_lens::Lenses>
```

The glass lens for this frame. `None` for a captured cursor (it is the real pixels) or when `wants_lens` says the pack wants none. It uses the same tilt the sprite is drawn with.

## FrameRenderer::draw_pointer

```rust
pub(super) fn draw_pointer(&mut self, pose: &FramePose)
```

Builds this frame's `Canvas` from either the captured bitmap (`CapturedCursors::draw`, sized from the shown source width) or the synthetic cursor (`cursorset::draw`), never both. The pointer layer is repainted only when the canvas differs from the last one, so a resting pointer is drawn and uploaded once.
