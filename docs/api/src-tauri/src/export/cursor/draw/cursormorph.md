# src-tauri/src/export/cursor/draw/cursormorph.rs

Cross-fading one cursor STATE into the next, for a `material: "glass"` pack only.

**Why glass packs alone.** Crystal's shapes are objects, not pictures of pointers - a frosted disc for the pointer, a horizontal pill for text, an oriented capsule for a resize - so snapping from one to the next reads as a different object being swapped in rather than one thing changing. Instead the placed box is interpolated from the previous kind's to the new one's over `fx_lens::MORPH_MS`, both sprites are drawn stretched into THAT box, and their alphas cross-fade through it. Plain packs never come here: their cursors are pictures of pointers, and stretching an arrow into a text bar would look like a bug. They hand over in place instead (`face::shares`).

**Why the lens rides along.** `fx_lensbuild::lens_of` places the refraction on the same box and blends the same two silhouettes (`fx_lens::morph_mask`), so the bent frame morphs with the glass rather than jumping under it. Both sides read `fx_lensbuild::morph_at`, which is the single source of "which shapes, how far along".

## sprite_box

```rust
pub fn sprite_box(spr: &CursorSprite, pos: (f32, f32), size_px: f32, bounce: f32) -> [f32; 4]
```

A sprite's placed box in OUTPUT px as `[x0, y0, w, h]`: the hotspot lands on `pos`, and the scale is the canvas-relative one every cursor uses (`cursordraw::draw_cursor`), so a wide resize arrow stays wide instead of being stretched to the pointer's height.

THE one definition: `fx_lensbuild` places the lens with it and `draw_glass` blits with it, so the glass and the frame it bends can never disagree about where the cursor is.

### Inputs

- `size_px: f32` - the target full-canvas height in output px, i.e. `cursordraw::cursor_px(size, oh, panel)`.
- `bounce: f32` - `cursordraw::bounce_scale`'s click dip. Scaling here rather than at the call sites is what keeps the box centred on the hotspot through the dip.

## lerp_box

```rust
pub fn lerp_box(a: [f32; 4], b: [f32; 4], m: f32) -> [f32; 4]
```

`a` lerped to `b` by `m`, component-wise, with `m` clamped. `m` arrives already eased by `fx_lens::kind_morph` - the easing is not repeated here, so a caller that wants a linear blend can have one.

## morph_box

```rust
pub fn morph_box(prev: &CursorSprite, cur: &CursorSprite, m: f32, pos: (f32, f32),
                 size_px: f32, bounce: f32) -> [f32; 4]
```

The box the cursor occupies this frame: `cur`'s own once settled, or the interpolation from `prev`'s while a kind change is still easing. Because both boxes put their own hotspot on `pos`, every point along the interpolation does too - a morph changes shape without the cursor drifting off its own point.

## in_box

```rust
fn in_box(spr: &CursorSprite, dest: [f32; 4], alpha: f32, angle_deg: f32) -> Stamp
```

The stamp that stretches `spr` into `dest`: the hotspot's place inside the box, one scale per axis, and the rotation about the hotspot.

## GlassPose

```rust
pub struct GlassPose<'a> { pub prev: CursorType, pub kind: CursorType, pub morph: f32, pub angle_deg: f32, pub panel: f32, pub alpha: f32, pub trail: &'a Trail, pub out_t: u32 }
```

The two states, how far the change is along, the angle, the panel factor, the opacity, the frame's trail and the output time, which picks the picture of the waiting state.

## draw_glass

```rust
pub fn draw_glass(cp: &CursorPrep, out: &mut Canvas, pos: (f32, f32), g: GlassPose, clip: Clip, ev_t: u32, c: &CursorSettings)
```

A glass pack's cursor for one frame: the motion streak, then the outgoing state at `1 - morph` and the incoming at `morph`, both in one interpolated box. Missing kinds fall back to Arrow.

The streak uses the current state only; dissolving each copy through a second shape reads as noise. The pictures of the waiting state must keep one outline, because the lens mask is per kind and is taken from `busy.png`.

### Used by

- `src-tauri/src/export/cursor/pack/cursorset.rs` - `draw`, on the glass branch.
