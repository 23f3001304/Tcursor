# src-tauri/src/export/fx/mask/mod.rs

Submodule overviews for the **mask** group: the rectangular regions a user draws over the picture to blur a password, pixelate a name or highlight one corner of the frame. A mask is an `EffectRegion` whose `kind` is `Blur`, `Pixelate` or `Highlight` (`EffectKind::is_mask`), authored in canvas fractions.

**The group has two halves that never meet.** A Highlight darkens everything OUTSIDE its rect, so it is drawn over the finished frame by the effects pass: `fx_masks` projects it to output pixels, `maskdraw` and `fx_mask.wgsl` draw it. A Blur or a Pixelate hides something in the RECORDING, so it is applied to the decoded NV12 screen frame in source pixels before anything is composited: `privacy` resolves it, `veil` draws it, and `render/composite.rs` connects the two. That way the webcam, the cursor and every overlay are never under a blur, a camera zoom scales the blur with the content, and both compositors receive the same masked frame.

The group is a folder rather than loose files at the top of `export/fx/` for the reason `click`, `spot`, `lens` and `caption` already are: one overlay's data model and its renderers belong together, and `export/fx/` is long past four files.

`export/fx/mod.rs` re-exports the effects-pass leaf modules (`pub use self::mask::{fx_masks, maskdraw};`) so call sites outside the group keep short paths, the same shape `pub use self::caption::captiondraw;` already has. `privacy` and `veil` are not re-exported: their one caller, `render/composite.rs`, names them by their full path (`export::fx::mask::privacy`, `export::fx::mask::veil`).

The group also carries **`fx_mask.wgsl`**, which is not a Rust module and so has no doc page of its own: `fx_gpu_pipeline::build_pipeline` concatenates it onto `fx.wgsl`, so it sees that file's `u`. It is highlight-only and holds `rrect_sd` (the WGSL transcription of the one below), `mask_cov` and `mask_fx(col, px)`. A slot of the `u.mask` uniform is in use when the `w` of its second vec4 is 1 and empty when it is 0 (`fx_uniforms::pack_masks`); there are no kind ids.

Two shape helpers are re-exported at this level (`pub use self::rrect::{rrect_cov, rrect_sd};`) so callers outside the group write `export::fx::mask::rrect_sd` rather than naming the leaf file. That exists for `spot::spotdraw`, which is the one caller in a sibling folder, and for Track 2c's text plate after integration.

## fx_masks

The effects-pass projection: a Highlight's canvas-fraction rect becomes the output rectangle this frame draws, with its fade, its corner radius and its dim already resolved. Key items: `MaskDraw` (one highlight in output pixels: `mn`, `mx`, `r`, `feather_px`, `dim`, `alpha`), `masks_at(effects, scene, cam, src_full, ow, oh, region_t, default_dim) -> Vec<MaskDraw>` (highlights only), `HIDDEN_PANEL_ALPHA`. See `mask/fx_masks.md`.

## maskdraw

The CPU fallback for the highlight: a multiply outside the rounded rect. Key items: `draw_masks(out, ow, oh, masks)`. See `mask/maskdraw.md`.

## privacy

The privacy path's data half: the Blur and Pixelate regions live at an instant, in the recording's own pixels, with the fade applied to the blur radius or the pixel cell rather than to an opacity, the strength clamped to `edit::effect::STRENGTH_RANGE`, and any edge on the frame's border pushed past it so the corner rounding and the soft edge land outside the frame. Key items: `PrivacyMask` (`mn`, `mx`, `r`, `feather_px`, `amount_px`, `pixelate`), `strength_at(e, t) -> f32` (1 for the whole region, ramps outside it), `privacy_at(effects, sw, sh, t) -> Vec<PrivacyMask>`. See `mask/privacy.md`.

## veil

The privacy path's pixel half: blurs (three box passes on a downsampled grid) or pixelates (each cell's true average) rounded rectangles of an NV12 frame, luma at full resolution and chroma at half, with a soft edge that fades outward from the rect so the whole rect is covered. Key items: `apply_nv12(buf, sw, sh, masks)`. See `mask/veil.md`.

## rrect

The one rounded-rectangle shape in the tree, as a signed distance and as an antialiased coverage. Key items: `rrect_sd(x, y, mn, mx, r) -> f32` (signed distance, negative inside), `rrect_cov(x, y, mn, mx, r) -> f32` (`(0.5 - sd)` clamped, the half-pixel antialiased coverage). See `mask/rrect.md`.
