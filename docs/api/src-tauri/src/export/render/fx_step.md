# src-tauri/src/export/render/fx_step.rs

The effect passes and the pointer layer of one frame.

## Sight

```rust
pub(super) struct Sight<'a> { pub scene: &'a Scene, pub cam: Camera, pub cur: FramePoint, pub dims: (u32, u32), pub inset_w: f32 }
```

Where the window is and how it is seen, in the picture the effects are drawn on: the finished frame, or the window's own picture for looks.

## FrameRenderer::fx_passes

```rust
pub(super) fn fx_passes(&mut self, pose: &FramePose, looks: bool) -> (Vec<FxState>, Vec<FxState>)
```

The first list is the clip's own effects. With `looks` the grade comes second, on its own, because looks go in between; else it is in the first and the second is empty. With looks the spotlight does not cut a hole for the webcam.

1. When click FX are enabled, `fx_state::fx_state_at` builds spotlight, clicks and video FX. Effect regions are sampled at `pose.out_t`, the raw click and hold streams at `pose.ev_t`.
2. `fx_masks::masks_at` projects the Highlight rectangles. It takes `coordmap::full_src(sw, sh)`, not `scene.src`: a mask's fractions are of the whole recorded canvas, so it stays put when a display switch changes what is shown.
3. `lenses` places the glass cursor's lens.
4. `fx_state::passes` turns these and `self.grade` into the passes (`fx_state.md`).

Blur and Pixelate are not here: they are applied to the recording in `render_at`.

## FrameRenderer::built

```rust
pub(super) fn built(&mut self, pose: &FramePose, s: &Sight, webcam: bool) -> (Option<FxState>, Vec<MaskDraw>)
```

Steps 1 and 2 for one `Sight`.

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
pub(super) fn lenses(&self, pose: &FramePose, s: Sight) -> Option<Lenses>
```

The glass lens for this frame. `None` for a captured cursor (it is the real pixels) or when `wants_lens` says the pack wants none. It uses the same tilt the sprite is drawn with (`pose.tilt_deg`).

## FrameRenderer::draw_pointer

```rust
pub(super) fn draw_pointer(&mut self, pose: &FramePose)
```

Builds this frame's `Canvas` from either the captured bitmap (`CapturedCursors::draw`, sized from the shown source width) or the synthetic cursor (`cursorset::draw`), never both. The pointer layer is repainted only when the canvas differs from the last one, so a resting pointer is drawn and uploaded once.
