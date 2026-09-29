# src-tauri/src/export/render/composite.rs

The per-frame half of `FrameRenderer`: one `impl` block holding the composite pass and the lens build it needs, plus one private free function, `veiled`, that applies the privacy masks to a screen buffer. Split out of `render/mod.rs`, which now holds the struct and the one-time `new`, and it follows the same convention as the sibling `accessors.rs` and `step.rs` - the type is declared once and its methods are grouped by the job they do.

## veiled

```rust
fn veiled<'a>(buf: &'a mut Vec<u8>, src: &'a [u8], effects: &[EffectRegion],
              (sw, sh): (u32, u32), t: u32) -> &'a [u8]
```

The NV12 screen frame `src` with the privacy masks that are live at output time `t` applied. The answer is a slice of either `src` itself or `buf`.

1. `privacy_at(effects, sw, sh, t)` resolves the Blur and Pixelate regions live at `t`.
2. If there are none, `src` comes back as it is: nothing is copied and `buf` is not touched, so a project with no privacy mask, or an instant outside every region and its ramps, pays nothing.
3. Otherwise `buf` is cleared, `src` is copied into it, `veil::apply_nv12` blurs or pixelates the copy in place, and the copy is returned.

*Why a copy:* `src` is a shared borrow of a frame the caller keeps. The export loop reuses one decoded frame for every output frame that maps to the same source frame (the plan asks for no new decode then), it keeps raw copies of frames for the dissolves still to come, and the preview holds its own decoded buffers. Masking in place would carry one frame's blur into the next, compound it, and mask a latched frame a second time when it was used again.

*Why `t` is a parameter and not the pose's time:* a screen layer is a picture from its own moment, and each is masked with the masks live at that moment. See `composite_at`.

## FrameRenderer::composite_at

```rust
pub fn composite_at(&mut self, pose: &FramePose, screen: &[u8], held: Option<&[u8]>,
                    latched: Option<&[u8]>, webcam: Option<(&[u8], u32, u32)>,
                    out: &mut Vec<u8>)
```

Composites one output frame into `out`.

### Inputs

- `pose` - the resolved pose from `step_camera`. Its `out_t`, `clip_mix` and `mix` say which instants and which dissolves this frame has.
- `screen` - the CURRENT decoded screen frame as NV12, raw: no mask and no dissolve applied. The export loop passes the pipe's held frame and the preview its own decode.
- `held` - the screen frame the caller latched before the mid-take display switch this frame is inside (`FramePose::hold` says which frame to latch, `FramePose::mix` says a switch is in flight), and `None` on every frame outside one - which is every frame of a take that never switched. Raw. Only read while `pose.mix` is `Some`.
- `latched` - the outgoing clip's last frame, latched at the clip join this frame is dissolving from (`FramePose::clip_mix`), and `None` on every frame outside a clip dissolve. Raw. Only read while `pose.clip_mix` is `Some`. The export loop passes its `clip_held` frame when the stored clip index equals `clip_mix.prev_clip`, so a stale latch is never blended; the paused preview decodes it (`preview/compose.rs`'s `latched_frame`).
- `webcam`, `out` - the decoded webcam frame and the caller-owned BGRA output buffer, as `render/mod.md` describes.

Both dissolves are blended here, inside the renderer, so the exporter and the one-shot preview reach them through one path and neither compositor needs a second screen input.

### Implementation

1. The current frame, masked at `pose.out_t`: `veiled(&mut self.mask_buf, screen, ...)`.
2. **The clip dissolve**, when `pose.clip_mix` and `latched` are both present. The latched frame is masked at `clip_mix.prev_out_ms` (into `self.prev_buf`), and `screen_mix::blend_into` blends it under the current frame at `clip_mix.alpha`, the INCOMING clip's weight, into `self.clip_buf`. `pose.scene.src` is both the source and the destination rect, an identity resample except where a clip boundary coincides with a display switch (`clipmix.md`).
3. **The display-switch dissolve**, when `pose.mix` and `held` are both present. The held frame is masked at `mix.hold_ms` (into `self.prev_buf` again: step 2 has finished with it), then resampled from `mix.prev_src` into `pose.scene.src` and blended under the result of step 2 at `mix.alpha`, into `self.mix_buf`.
4. `compositor.composite_into` - background, screen panel, webcam panel - from whichever buffer steps 1 to 3 ended on, writes `out`.
5. The lens, from `lenses`, but only when the captured-cursor path is not the one drawing.
6. `fx_pass` (`render/fx_step.rs`) - the FX and caption passes, and the file the parity features add themselves to. The Highlight masks are drawn here; the privacy masks are not.
7. The cursor, one of two ways: the captured OS cursor's own pixels (`cursor::captured`), or the cursor pack's sprite (`cursor::cursorset::draw`).

The export loop (`pipeline/frame_loop.rs`) and the paused editor frame (`preview/compose.rs`) both draw through this one function, so steps 1 to 3 are the one place a privacy mask is applied for either.

### Why each layer is masked at its own instant, and then blended

A dissolve puts pictures from different moments into one frame. The outgoing clip's picture is FROZEN: it is that clip's last frame, latched at the join, and it keeps showing for the whole window. Suppose the masks were resolved once, at the instant on display, and applied to the blend. A frozen frame taken from inside a protected range would then be masked only with whatever is live at the display instant, and once that range and its fade had ended the frozen frame would come back sharp, at partial opacity, for the rest of the window. So each layer is masked with the masks live at ITS moment - the current frame at `out_t`, the clip's latched frame at `prev_out_ms`, the display switch's held frame at `hold_ms` - and only then blended. `a_clip_dissolve_keeps_the_latched_frame_masked_after_the_region_ends` (`tests/privacy_masks.rs`, `veil.md`) pins it, on the paused preview and on a real export.

Masking each layer and then blending gives the same picture as blending and then masking whenever the layers share a mask list, because a blur or pixelate and the blend are both linear (up to byte rounding). A frame that is not in a dissolve is therefore unchanged by doing it per layer; the two forms differ only where the layers' moments see different masks, which is the point. The preview does the same per layer (`compositeFrame.ts` masks the current video with `privacyAt(effects, tOut)` and the dissolve's outgoing video with `privacyAt(effects, prevOutMs)`).

*Why raw inputs:* the export loop latches `held` and `clip_held` as raw copies of the decoded frame (`frame_loop.md`), before any mask or dissolve, so a mask is never applied to a frame twice and each latched frame is masked at its own instant when it is used.

### Why the privacy pass sits on the screen buffer, before the compositor

The effects pass used to blur the finished output frame. That had four faults, all consequences of where it ran: the GPU blur left text readable as ghosted copies; the opacity fade showed the sharp picture for the first and last part of every region; the frame it blurred already held the webcam bubble and everything else drawn on top of the recording; and the strength was fixed in output pixels, so a camera zoom weakened it. Applied to the recording before compositing, in source pixels, the mask is part of the picture: nothing composited later is under it, a zoom scales it with the content, and the fade changes the radius (`privacy::strength_at`). Both compositors, GPU and CPU, receive the same masked NV12 buffer, so they cannot diverge, and there is one blur implementation to keep right (`mask/veil.md`).

*The four scratch buffers.* `mask_buf` (the masked current frame), `prev_buf` (the masked outgoing layer of whichever dissolve is being built), `clip_buf` (the clip blend) and `mix_buf` (the display-switch blend) are fields of `FrameRenderer`, each cleared and refilled as needed, so a 60 fps walk allocates once for each and a frame with no privacy mask and no dissolve touches none of them. `prev_buf` serves both dissolves because their uses do not overlap: the clip step is finished with its masked layer (blended into `clip_buf`) before the display-switch step refills it.

The privacy lists have no `HIDDEN_PANEL_ALPHA` test and take nothing from `pose.scene` or `pose.cam`: a mask sits on the recording's canvas, whichever part of it the layout or the camera shows.

## FrameRenderer::lenses

```rust
fn lenses(&self, pose: &FramePose, ow: u32, oh: u32, sc: &crate::export::scene::Panel, inset_w: f32) -> Option<crate::export::fx::fx_lens::Lenses>
```

The glass lenses for this frame, or `None` when the cursor pack does not want one (`fx_lensbuild::wants_lens`, which also answers `None` for a plain OS cursor). Private, and called from `composite_at` only when the captured-cursor path is NOT drawing - a captured cursor is already the real pixels, so magnifying them twice would be wrong.
