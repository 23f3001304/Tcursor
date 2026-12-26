# src-tauri/src/export/cursor/draw/captured.rs

The REAL OS cursor, composited from the layer the recorder captured (`events::track::cursorlayer`). This is what "System" means on any recording made since the capture went cursor-free: the actual bitmap that was on screen, at the raw recorded point, with none of the Enhanced polish - no follow glide, no path idealization, no click bounce, no motion trail.

The three styles now split cleanly:

| Style | Layer present | What draws |
| --- | --- | --- |
| System | yes | this file - the captured bitmap |
| System | no (pre-layer recording, cursor baked in) | nothing (`cursorset::prep` returns `None`) |
| System | no (pre-layer Enhanced/Hidden take) | `cursorset`'s plain-OS arrow |
| Enhanced | either | `cursorset` - the synthetic sprite stack, unchanged |
| Hidden | either | nothing |

## draws_captured

```rust
pub fn draws_captured(style: CursorStyle, has_layer: bool) -> bool
```

Whether this frame draws the captured cursor instead of the synthetic one.

### Inputs

- `style: CursorStyle` - read LIVE from the edit doc, not cached on the renderer, so switching style in the editor takes effect in the warm preview immediately (the same reason `cursorset::draw` re-reads it per frame).
- `has_layer: bool` - a property of the RECORDING (`CapturedCursors::load` succeeded), never of the doc.

### Returns

`true` only for `System` with a layer. That is the single gate: when it is true the renderer skips the synthetic path entirely, which is what makes the plain-arrow fallback apply *only* where there is no layer to composite.

## content_scale

```rust
pub fn content_scale(panel: f32, inset_w: f32, sw: u32) -> f32
```

Output pixels per SOURCE pixel for this frame's screen panel - the scale that keeps the captured cursor at its true size **relative to the screen content**.

### Inputs

- `panel: f32` - the screen panel's width against the export's fixed `inset_w` reference, from `cursorset::frame_placement` (0.1..1.0).
- `inset_w: f32` - the full inset region's width in output pixels.
- `sw: u32` - the SOURCE video's width in pixels (`FrameRenderer.sw`, from `probe_dims`).

### Returns

`panel * inset_w / sw`. Since `panel * inset_w` IS the screen panel's own width, this is exactly `screen.rect.w / sw` - the same ratio the compositor draws the screen content at. Writing it through `panel` keeps the factor the synthetic cursor shares visible, and applies the panel shrink exactly ONCE (multiplying `panel` by `screen.rect.w / sw` would square it, so a half-width custom-arrangement panel would quarter the cursor).

*Why width and not height:* `coordmap::to_panel` maps the source into the panel rect on each axis independently, and the synthetic path's `panel` is width-derived too - so width keeps all three consistent. For the aspect-fitted layouts the two ratios agree anyway.

*What it fixed:* before this, the captured bitmap was drawn at its captured pixel size scaled by `panel` alone, so a 4K take exported at 1080p showed a cursor about twice its true on-screen proportion. A take whose source and inset widths match is unaffected (the factor is 1).

*Degenerate `sw`:* clamped to 1, so a zero can never divide.

`sw` is the source width the panel actually SHOWS - `Scene.src.w`, which is the whole canvas unless a mid-take display switch cropped it. Feeding the canvas width there after a switch would size the cursor against pixels the panel is not drawing, shrinking it against its own content.

## CapturedCursors

```rust
pub struct CapturedCursors { sprites: HashMap<u32, CursorSprite>, layer: CursorLayer }
```

The recording's cursor layer, decoded once per `FrameRenderer`: every captured bitmap as a `CursorSprite` (BGRA, so it can be stamped like any other), keyed by layer id, plus the timeline saying which was showing when.

Held as an `Option` field on `FrameRenderer` beside `cprep`, and built in `FrameRenderer::new` for the same reason: it is edit-independent, so a warm preview must not redo it on every doc change.

## CapturedCursors::load

```rust
pub fn load(paths: &ProjectPaths) -> Option<Self>
```

Load `cursor/layer.json` and decode each entry's PNG.

### Returns

`Some` when at least one bitmap decoded; `None` for a recording with no layer, or one whose PNGs are all unreadable. Never an error - a missing layer just means the synthetic path stays in charge.

### Implementation

Each PNG is decoded with `pipeline::pngio::bgra` and wrapped by the private `sprite`, whose `hot` is the pixel hotspot as a 0..1 fraction and whose `canvas_h` is the bitmap height.

## CapturedCursors::sprite_at

```rust
pub fn sprite_at(&self, t_ms: u32) -> Option<&CursorSprite>
```

The bitmap showing at EVENT time `t_ms` (`pose.ev_t`, the raw-stream clock - not output time), via `CursorLayer::id_at`. `None` before the first sample, or if that id's PNG failed to decode.

## CapturedCursors::draw

```rust
pub fn draw(&self, out: &mut Canvas, cur: FramePoint, cam: Camera, screen: &Panel, inset_w: f32, sw: u32, ev_t: u32)
```

Stamps the recorded bitmap for this frame.

### Inputs

- `out` - the frame's canvas.
- `cur` - the raw recorded point: for System without a baked cursor `smoothness_at` and `idealize_at` are 0, so `Cursor::at` returns the sample itself.
- `cam`, `screen`, `inset_w` - go through `cursorset::frame_placement`, shared with the synthetic path.
- `sw` - the width of the source the panel shows, for `content_scale`.
- `ev_t` - event time, for `sprite_at`.

### Implementation

One stamp with the hotspot on the placed point, scale `content_scale(panel, inset_w, sw)` on both axes, no rotation, streak or bounce, alpha and clip from the placement. Nothing when the panel is gone or no sprite is known for `ev_t`.

### Behaviors

- `content_scale_is_the_source_to_panel_ratio_with_the_panel_shrink_applied_once` - includes that a half-width panel halves the size.
- `only_system_with_a_layer_draws_the_captured_cursor`.

## sprite

```rust
fn sprite(png: &[u8], hx: u32, hy: u32) -> Option<CursorSprite>
```

Decodes one captured bitmap into a `CursorSprite`.

### Used by

- `src-tauri/src/export/render/fx_step.rs` - `FrameRenderer::draw_pointer`.
