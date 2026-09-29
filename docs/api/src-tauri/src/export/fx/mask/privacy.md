# src-tauri/src/export/fx/mask/privacy.rs

The Blur and Pixelate regions of the edit document, resolved for one instant and expressed in the RECORDING's own pixels. This is the data half of the privacy path: `veil.rs` is the pixel half, and `render/composite.rs` connects the two by resolving the list here and handing it to `veil::apply_nv12` before the compositor runs.

**Why a privacy mask is not an effects-pass mask.** Blur and pixelate used to be drawn by the FX pass over the finished output frame (a 13-tap disc in `fx_mask.wgsl`, three box passes in `maskdraw.rs`). That had four faults, and all four come from WHERE the blur ran rather than from the kernel:

1. The GPU disc left text readable as ghosted copies.
2. The fade was an opacity mix between the sharp and the blurred picture, so for the first and last 250 ms of every region (the default fades) the sharp content showed through.
3. The frame it blurred already held the webcam bubble and everything else composited on top of the recording, so those were blurred too.
4. The strength was fixed in OUTPUT pixels, so a camera zoom magnified the content and left the blur behind: the same region got weaker the further in the camera went.

Now the mask is applied to the decoded NV12 screen frame before any compositing, in source pixels. The webcam, the cursor, the captions, the text and the highlights are never under it; a zoom scales the blur together with the content; and the fade changes the blur's radius (or the pixel cell's size) instead of mixing in the sharp frame. Both compositors, GPU and CPU, receive the same masked buffer, so the two cannot diverge.

`privacy_at` deliberately takes no scene, camera or output size. A privacy mask sits on the recording's canvas, so a layout change, a zoom or a mid-take display switch neither moves nor resizes it, and the `HIDDEN_PANEL_ALPHA` test that `fx_masks::masks_at` makes has no counterpart here: under a hidden screen panel the masked frame is simply not shown.

The preview computes the same numbers in `src/editor/stage/mask/privacy.ts` (`privacyStrength`, `privacyAt`, `privacyPx`), and both test files use the same sample points.

## PrivacyMask

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrivacyMask {
    pub mn: [f32; 2], pub mx: [f32; 2], pub r: f32,
    pub feather_px: f32, pub amount_px: f32, pub pixelate: bool,
}
```

One privacy mask as this frame applies it. **Every length is in SOURCE pixels**, the pixels of the decoded screen frame (`FrameRenderer::sw` by `sh`), which is what lets `veil` work on the NV12 buffer without knowing anything about the scene.

- `mn`, `mx` - the rect's top-left and bottom-right corners: the region's canvas fractions times the recording's size, clamped to the frame - except that an edge within one pixel of the frame's border is moved PAST it by `r + feather_px + 1` (see `one`). So, like `MaskDraw`'s, they can lie outside the frame, and only on the sides where the mask reaches the border.
- `r` - the corner radius: the in-frame rect's SHORT side times `roundness` (default `DEFAULT_MASK_ROUNDNESS`, clamped to 0.5). It is taken before any edge is pushed out, so it does not grow with the push.
- `feather_px` - the soft-edge width: the recording's height times `feather` (default `DEFAULT_MASK_FEATHER`). `veil` divides the rounded-rect signed distance by `max(feather_px, 1)` and the coverage falls from 1 at the outline to 0 one `feather_px` OUTSIDE it, so the whole rect is covered and the edge lies wholly outside it.
- `amount_px` - the strength at this instant, ALREADY scaled by the fade ramp: for a blur the radius of each box pass in luma pixels, for a pixelate the edge of one cell.
- `pixelate` - `true` for a Pixelate region, `false` for a Blur.

There is no alpha field. Coverage in `veil` carries only the soft edge; the fade lives in `amount_px`.

### Used by

- `src-tauri/src/export/fx/mask/veil.rs` (`apply_nv12`) - the pixel half.
- `src-tauri/src/export/render/composite.rs` (`veiled`, called by `FrameRenderer::composite_at`) - builds the list for each screen layer of the frame, each at its own instant.

## strength_at

```rust
pub fn strength_at(e: &EffectRegion, t: u32) -> f32
```

The region's strength at output time `t`, 0 to 1:

- from `start_ms` up to but not including `end_ms` it is exactly 1.0 - the whole region the user marked is at full strength;
- before `start_ms` it ramps up over `fade_in_ms`: `1 - (start_ms - t) / fade_in_ms`, so 0 at `start_ms - fade_in_ms` and 1 at `start_ms`;
- from `end_ms` it ramps down over `fade_out_ms`: `1 - (t - end_ms) / fade_out_ms`, so 1 at `end_ms` and 0 at `end_ms + fade_out_ms`;
- a fade of 0 ms is a hard cut: 0 outside the region.

*Why the ramps live OUTSIDE the region:* the fade is the visible step between "not covered" and "covered". If it sat inside the region, the first and last `fade_in_ms` / `fade_out_ms` of a region the user drew over a password would show that password partly readable. With the ramps outside, every instant the user marked is fully covered and the fade is extra margin around it.

*Why it does not use `spot::spotlight_sim::region_alpha`:* that function fades INSIDE the region (the smaller of the two ramps from each end) and is what a Highlight still uses, which is right for a dimming effect and wrong for a redaction.

The result is not an opacity. `one` turns it into a blur radius or a cell size, so a half-strength instant is a half-radius blur, not a half-transparent one.

### Behaviors

- `strength_is_full_inside_the_region_and_ramps_outside_it` - a region `[1000, 3000)` with fades of 200 and 400 ms: 0 up to 800, 0.5 at 900, 1 at 1000, 2000, 2999 and 3000, 0.5 at 3200, 0 from 3400. `privacy.test.ts` pins the same eleven rows.
- `zero_length_fades_cut_hard_at_the_region_bounds` - with both fades 0, strength is 0 at 999, 1 at 1000 and 2999, 0 at 3000.

### Used by

- `src-tauri/src/export/fx/mask/privacy.rs` (`privacy_at`) - its answer is the `k` that `one` scales the amount by.

## privacy_at

```rust
pub fn privacy_at(effects: &[EffectRegion], sw: u32, sh: u32, t: u32) -> Vec<PrivacyMask>
```

Every privacy mask live at output time `t`, in the order they must be applied.

### Inputs

- `effects` - the document's effect regions, already on the OUTPUT clock (`EditState::load` runs `remap_doc` first), every kind included and everything but Blur and Pixelate filtered out here.
- `sw`, `sh` - the recording's decoded size, `FrameRenderer::sw` and `sh` (after `meta::even_screen`, so both are even). The rect fractions and the strength are multiplied by these.
- `t` - output-clock milliseconds: the instant of the layer being masked. `composite_at` asks for `FramePose::out_t` for the current frame, `ClipMix::prev_out_ms` for a clip dissolve's latched frame and `SpanMix::hold_ms` for a display switch's held frame, because each is a picture from its own moment (`composite.md`).

### Returns

A `Vec<PrivacyMask>` sorted by `(layer, index)`, possibly empty. An empty list is the common case, and `veiled` then hands the frame on untouched, so a project with no privacy masks pays nothing.

### Implementation

1. Keep the regions whose kind is `Blur` or `Pixelate`, tagged with `(layer, index)`, and sort by that pair: a higher layer is applied after a lower one, and the array index breaks ties so the order cannot change between frames.
2. For each, `strength_at(e, t)` and then `one`; a region for which `one` answers `None` is dropped.

*Why every live region is returned:* like `masks_at`, masks compose. Two blurs over two different passwords must both be applied, so there is no winner to elect.

### Behaviors

- `privacy_at_takes_blur_and_pixelate_in_source_pixels_and_layer_order` - on a 1920x1080 recording a Blur on layer 1 and a Pixelate on layer 0 come back pixelate first; a Spotlight, a Highlight and a rectless Blur are not returned; the corners, the default strength (21.6 px), feather (10.8 px) and corner radius (25.92 px) are the fractions times 1080.
- `the_ramp_grows_the_blur_radius_and_the_pixel_size` - at half strength a blur is 10.8 px (half of 21.6) and a pixel cell is 10.22 px (half way from one pixel to 19.44 px); before the ramp starts there is no mask at all.
- `an_edge_on_the_frame_border_is_pushed_past_it` - a Blur over `[0, 0, 0.2, 0.2]` of a 1920x1080 recording has `r` 12.96 (0.06 of the 216 px short side), a `mn` at or beyond `-(r + feather_px)` on both axes, so the corner rounding and the soft edge land outside the frame, and an unchanged `mx` of (384, 216).
- `a_rect_hanging_off_the_frame_reaches_past_it` - a rect `[0.9, 0.9, 0.3, 0.3]` reaching past the right and bottom edge has a `mx` at or beyond `size + r + feather_px` on both axes, and an unchanged `mn` of (1728, 972).
- `a_strength_outside_the_ops_range_is_clamped_on_the_way_in` - a `strength` of 1e16 gives an `amount_px` of 129.6 (0.12 of 1080) and a `strength` of -3 gives 2.16 (0.002 of 1080).

### Used by

- `src-tauri/src/export/render/composite.rs` (`veiled`) - up to three times per frame, before the compositor: the current frame, a clip dissolve's latched frame and a display switch's held frame.

## one

```rust
fn one(e: &EffectRegion, w: f32, h: f32, k: f32) -> Option<PrivacyMask>
```

Turns one region into a `PrivacyMask`. `w` and `h` are the recording's size and `k` is `strength_at`'s answer.

Returns `None` when the region has no `rect`, when `k` is 0 or less, or when the rect clamped into the frame has a shorter side under one pixel (a sliver with nothing to draw).

The arithmetic, all in source pixels:

- `mn` and `mx` start as `[x * w, y * h]` and `[(x + rw) * w, (y + rh) * h]` for the region's `rect` `[x, y, rw, rh]`, each coordinate clamped into the frame. A rect hanging over an edge is cut to the frame, not dropped.
- `r` is the in-frame rect's SHORT side times `roundness` (default `DEFAULT_MASK_ROUNDNESS`, clamped to 0..0.5), and `feather_px` is `h` times `feather` (default `DEFAULT_MASK_FEATHER`, floored at 0).
- **An edge on the frame's border is pushed past it.** With `past = r + feather_px + 1`, on each axis a `mn` at or below 1 becomes `-past` and a `mx` at or above `size - 1` becomes `size + past`. *Why:* the corner rounding and the soft edge both lie OUTSIDE the outline (`veil.md`), so a mask that stops at the border would show them inside the frame: the rounded corner would cut the rect short of the frame's corner and leave a small sharp triangle there, and the soft edge around that corner would curve into the frame instead of running straight into the border. Moving the edge `past` beyond the border puts both outside the frame, and the mask covers right up to the border and into the corner. `r` is worked out before the push, from the in-frame short side, so the corners that do not touch the border keep the radius the user set. The test is one pixel wide, so a rect that stops a pixel short of the border counts as being on it. *A consequence for a pixelate:* its grid is anchored at `mn`, so against the top or left border the anchor moves `past` outside the frame and the first visible row and column of cells are partial.
- `full = h * strength`, with `strength` defaulting to `DEFAULT_BLUR` (0.020) for a Blur and `DEFAULT_PIXEL` (0.018) for a Pixelate and then clamped to `STRENGTH_RANGE` (0.002 to 0.120, `edit::effect`). The strength is a fraction of the RECORDING's height, whatever size the export is. *Why clamp here when the ops already do:* `edit::ops::effects` clamps a strength written through `update_effect`, but a document can arrive with any float in that field (a hand-edited or older `edit.json`), and the clamp bounds the radius `veil` is asked for.
- A blur takes `amount_px = full * k`. A pixelate takes `amount_px = 1 + max(full - 1, 0) * k`, so its cell grows from one pixel to the full size. *Why the pixelate ramp starts at 1 and not 0:* a cell of 0 pixels has no meaning, and a cell of one pixel is the frame as it is, so the ramp starts from "unchanged" the way the blur's radius starts from 0.
