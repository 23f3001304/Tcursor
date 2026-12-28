# src-tauri/src/export/render/meta.rs

Small data-only types returned by `FrameRenderer`, split out of `mod.rs` (which was at the 200-line budget) purely for size. `RenderMeta`/`FramePose` are re-exported as `render::RenderMeta`/`render::FramePose` (`pub use meta::{FramePose, RenderMeta};` in `mod.rs`) so existing callers are unaffected by the split; `even_screen` and `webcam_size` sit with the fields they fill in.

## RenderMeta

```rust
pub struct RenderMeta {
    pub tl: Timeline, pub video_start: u64, pub video_end: u64, pub out_w: u32, pub out_h: u32,
    pub sw: u32, pub sh: u32, pub screen_bytes: usize, pub audio_offset_ms: i32,
    pub screen_crop: Option<(u32, u32)>,
    pub webcam_w: u32, pub webcam_h: u32,
    pub trim: crate::edit::model::Trim,
    pub mic_volume: f32, pub sys_volume: f32,
}
```

All information the export (or preview) loop needs to set up its raw decoders and drive the frame loop, returned by `FrameRenderer::new` so the caller never needs to re-read the project files.

**Fields and why each is here:**

- `tl: Timeline` - per-frame wall-clock timestamps and audio offsets from `build_timeline`. *Why:* the export loop indexes this to advance the screen decoder to the captured frame active at each output time.
- `video_start: u64` - timestamp (ms) of the first captured frame. *Why:* the loop's time variable `t = video_start + k * 1000 / OUT_FPS`.
- `video_end: u64` - timestamp of the last captured frame (at least `video_start + 1`). *Why:* `total_out = (video_end - video_start) * OUT_FPS / 1000` drives the loop bound.
- `out_w: u32`, `out_h: u32` - output canvas dimensions in pixels. *Why:* `FrameRenderer` owns the layout after `new()`, so the caller gets these from meta rather than re-reading the layout struct.
- `sw: u32`, `sh: u32` - the screen decode's dimensions: the probe result rounded down to even by `even_screen`. *Why:* needed to allocate the `screen_bytes`-sized decode buffer, and nv12 has no odd sizes.
- `screen_crop: Option<(u32, u32)>` - `Some((sw, sh))` when the capture was odd-sized and the decoders must crop to it (`RawDecoder::spawn`'s `crop`), else `None`. *Why:* see `even_screen`.
- `screen_bytes: usize` - `sw * sh * 3 / 2`: exact NV12 buffer size for the screen decoder (Y plane + half-res interleaved UV - cheaper to decode/pipe than BGRA; the frame engine converts to RGB). *Why:* pre-computed to avoid re-doing the multiply at every `RawDecoder::spawn` call.
- `webcam_w: u32`, `webcam_h: u32` - the webcam decode size from `webcam_size`: the file's own shape. Each panel cover-crops it at composite time (`gpu::frame::cover_rect`). Decoders pass the pair to `RawDecoder::spawn`; an nv12 frame is `w * h * 3 / 2` bytes.
- `audio_offset_ms: i32` - the user's manual mic-sync nudge from settings. *Why:* carried here so `exporter.rs` does not need to reload the edit doc a second time after `new()`.
- `trim: crate::edit::model::Trim` - the doc's trim window, unresolved (see `Trim::resolve`). *Why:* `exporter::export` resolves it against its own `video_end - video_start` and gates the frame loop (`pipeline::trim_frame_bounds`), again avoiding a second doc load.
- `mic_volume: f32`, `sys_volume: f32` - linear gain multipliers from `Settings.audio_mic_volume`/`audio_sys_volume` (0 = muted, 1 = unchanged, up to 1.5). *Why carried here rather than reloaded in `exporter.rs`:* same reasoning as `audio_offset_ms` - `FrameRenderer::new` already loaded settings once; `exporter::export` passes both straight through to `audio_mux::Sound`.

### Used by

`exporter::export` reads every field to set up the decoders and drive `0..=total_out`.

## FramePose

```rust
pub struct FramePose {
    pub ev_t: u32,
    pub out_t: u32,
    pub scene: Scene,
    pub cur: FramePoint,
    pub cam: Camera,
    pub mix: Option<crate::export::render::spans::SpanMix>,
    pub hold: Option<usize>,
    pub clip_mix: Option<crate::export::render::clipmix::ClipMix>,
    pub tilt_deg: f32,
    pub trail: Trail,
    pub follow: FramePoint,
    pub was: Option<(Camera, FramePoint)>,
    pub dt_ms: f32,
    pub cut: Option<crate::export::render::looks::Leaves>,
    pub empty: bool,
    pub leaves: Option<u32>,
}
```

`mix` and `hold` are the display-switch cross-dissolve's two halves and are `None` on every frame of a take that never switched. `mix` says this frame is inside a switch and carries the rect to blend FROM plus the eased 0..1 weight of the new picture; `hold` (a span index) says THIS frame's decoded screen buffer is the one to latch, because the next output frame is already past the switch. The latch is the raw decode, and `render_at` masks the held frame at `mix.hold_ms`. See `render::spans`.

`clip_mix` is the CLIP boundary's cross-dissolve, one level up and otherwise the same idea: `Some` only while a clip's `transition_in_ms` window is open, carrying the outgoing clip's index and the incoming clip's eased weight. `step_camera` fills it from the `ClipMixTrack` `walk_plan` resolved (`clipmix.md`); the exporter's frame loop reads it to decide whether to hand its latched `Pipes::clip_held` to `render_at`, which masks it at `clip_mix.prev_out_ms` and lets the engine blend it, and the paused preview reads it to decode the picture to hand over. `None` for a document with no clips, and for one whose clips carry no transition, which is what keeps such an export the export it was.

The resolved camera and scene for one output frame, returned by `step_camera` and passed unchanged to `render_at`. Grouping these values as a struct avoids passing them as separate arguments and lets the preview engine inspect the pose (e.g. to know zoom scale) without compositing.

**Fields and why each is here:**

- `tilt_deg`, `trail` - the pointer's lean and its last tenth of a second for the motion streak. They travel with the frame, so drawing keeps no history of its own.
- `follow`, `was`, `dt_ms`, `cut` - for the looks: the slow follower of the pointer, the camera and pointer one frame ago, the frame period, and inside a change-over the frame it left (`looks/mod.md`).
- `ev_t: u32` - EVENT time in ms (`t - events_ms`). *Why:* the raw recorded streams - mouse events (click ripples), the action log (hold-driven video FX, captions) and the cursor track/sprite - are all timestamped on the input trackers' clock. Pre-computing it in `step_camera` avoids re-doing the subtraction in `render_at`.
- `out_t: u32` - OUTPUT time in ms (`t - video_start`, 0 = first video frame). *Why:* every `EditDoc` region list (zooms, layout, effects, camera_moves) is stored on this clock, and it is the clock the editor timeline and TS preview use. `render_at` needs it as well as `ev_t` because the FX stage samples effect REGIONS on one clock and raw streams on the other. The two differ by ~800 ms on a real recording.
- `scene: Scene` - the two-panel layout (screen + camera rects/alphas) possibly modified by camera-shrink. *Why:* the engine, effect passes and cursor draw all need the scene; carrying it in the pose avoids re-calling `track.scene_at`.
- `cur: FramePoint` - cursor position mapped into the screen panel (output pixels). *Why:* needed for the zoom setpoint, by FX for click-ring placement, and by the cursor sprite draw.
- `cam: Camera` - zoom center + scale for this frame. *Why:* the engine zooms to this, and the FX + cursor layers project through it.

### Used by

`render_at` reads them. The preview engine (Task 2) will inspect `cam` and `scene` to derive the zoom level for display.

`empty` is a frame of a scene. `leaves` is the moment of the finished video whose picture the window shows while it melts into one.

## even_screen

```rust
pub fn even_screen(w: u32, h: u32) -> (u32, u32, Option<(u32, u32)>)
```

The screen decode's dims and, when the capture is odd-sized, the exact crop that evens it: `(w & !1, h & !1)`, floored at 2, plus `Some` of that pair only when it differs from the probe. **Why (2026-09-14).** nv12 has no odd sizes: ffmpeg pads the chroma plane and a frame no longer measures `w*h*3/2` bytes, so an odd 1697x955 window capture was read off the pipe 1327 bytes (a fraction of a row) late on every frame and the whole export slid and sheared. Dropping one column or row of a screen capture is invisible; resampling it would not be, which is why the decoders CROP (`ffio_decoder`'s `crop`) rather than scale. Tests: `an_even_capture_is_untouched_and_needs_no_crop`, `an_odd_capture_loses_one_column_or_row_and_says_so`.

## WEBCAM_ROWS

```rust
const WEBCAM_ROWS: u32 = 1440;
```

The tallest webcam decode.

## webcam_size

```rust
pub fn webcam_size(v: &VideoInfo) -> (u32, u32, Matrix)
```

The webcam decode size and colour matrix: the file's own size, shrunk (keeping its shape) only when taller than 1440, with even sides of at least 2 because nv12 has no odd sizes. Keeping the source size leaves the scaling to the engine.

Tests: `a_webcam_keeps_its_own_size_so_the_card_does_the_scaling`, `only_a_very_tall_webcam_is_shrunk_and_it_keeps_its_shape`.

### Used by

- `src-tauri/src/export/render/mod.rs` - `FrameRenderer::new`.
