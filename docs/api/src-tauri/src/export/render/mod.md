# src-tauri/src/export/render/mod.rs

Reusable per-frame renderer that owns all per-export setup except the raw decoders and the encoder sink. Extracted from `exporter.rs` so the same compositing code can serve both the export loop and the preview engine. The exporter calls `FrameRenderer::new` once, then `step_camera` + `render_at` once per output frame. The preview engine fast-forwards `step_camera` from 0 to a target time (cheap math, no decode) and composites once.

## OUT_FPS

```rust
pub const OUT_FPS: u64 = 60
```

Constant output frame rate (60 fps). Defined here so both `exporter.rs` and future preview code share a single source of truth for the encode rate.

## OUT_STEP_MS

```rust
pub const OUT_STEP_MS: f32 = 1000.0 / OUT_FPS as f32
```

The exact frame period of `OUT_FPS` in milliseconds - 16.666667, what every 60fps caller hands `step_camera` as its `dt_ms`. Deliberately **not** `1000 / OUT_FPS` (which is 16 in integer math): that rounding is the whole thing this constant exists to avoid. A frame loop running at some other rate (the exporter, whose `out_fps` is settings-resolved and can be 30) computes `1000.0 / out_fps as f32` itself rather than using this.

`RenderMeta` and `FramePose` - the two small data-only types `FrameRenderer::new`/`step_camera` return - now live in the sibling `meta.rs` (split out purely for size) and are re-exported here (`pub use meta::{FramePose, RenderMeta};`) so this file's own callers are unaffected. See `docs/api/src-tauri/src/export/render/meta.md`.

## FrameRenderer

```rust
pub struct FrameRenderer { /* private fields */ }
```

Owns all per-export setup that is not a raw decoder or encoder sink: event log, settings, layout, zoom regions, background pixels, frame engine, word and pointer layers, camera sim, cursor state, cursor sprite set, and action log. Initialized once per export/preview; then drives per-frame rendering via `step_camera` and `render_at`.

Private fields include:
- `settings: Settings` - cloned from the edit doc; drives all effect toggles per frame.
- `cfg: ZoomConfig` - derived from `settings.zoom`; used by `CameraSim::step`.
- `layout: Layout` - output canvas dimensions and screen-panel geometry.
- `track: LayoutTrack` - resolves the active `Scene` at any event time.
- `veils: [Vec<u8>; 3]` - scratch copies for the privacy masks of the live, clip and span pictures (`composite.md`). Empty until a mask is live.
- `cam_moves: CameraMoveTrack` - built once from `doc.camera_moves` (Task 4); `step_camera` samples it per frame to override the scene's camera-panel rect. Empty (the default) means "no override" - see `## camera` below.
- `regions: Vec<ZoomRegion>` - zoom regions with RAW canvas-space anchors (`fromedit::regions_from_doc`). *Why raw:* `step_camera` re-anchors them into each frame's own screen panel (`layout::anchor_frame`), so a layout transition or display switch mid-zoom carries a pinned aim with the content instead of leaving the camera on where the panel used to be (2026-09-14).
- `frame_regions: Vec<ZoomRegion>` - the scratch buffer that per-frame re-anchoring fills, handed to `CameraSim::step`; kept on the struct so a 60 fps walk allocates nothing.
- `bg: Vec<u8>`, `bg_rev: u64` - background BGRA and its revision; the engine uploads it only when the revision changes.
- `engine: Box<dyn FrameEngine>` - GPU or CPU engine, chosen once by `select_engine`.
- `words: words::Words`, `words_layer: Layer` - what is written on the frame and its drawn layer (`words.md`).
- `pointer: Canvas`, `pointer_layer: Layer` - the pointer's stamps and their drawn layer (`fx_step.md`).
- `matrix: Matrix` - the screen video's colour matrix.
- `webcam: (u32, u32, Matrix)` - webcam decode size and matrix.
- `sim: CameraSim` - stateful; must be stepped in frame-loop order.
- `spot_sim: fx_state::SpotlightSim` - stateful spotlight animation phase (breathing/halo/etc.), stepped alongside `sim` each frame inside `fx_state::fx_state_at`.
- `cursor: Cursor` - single owner of the mouse-event log and the cursor's polish settings - smoothness/idealize, applied by its rest/move path model (`cursor/path.md`) - (also where the click effects get their presses, via `cursor.downs()`). Replaces an older split where `FrameRenderer` held the event log directly alongside inline `cur_idx`/`cur_sx`/`cur_sy`/`cur_primed` smoothing fields, because a borrowed `Cursor<'a>` couldn't self-reference the same struct's event log without unsafe; `Cursor` now owns its data outright; constructed once in `new()` via `Cursor::new(events, screen, smoothness)` plus `set_idealize(path_idealize)` and `set_tilt(tilt)` (both through their `_at` variants, so plain-OS mode gets the raw path and no lean), and `step_camera` simply calls `self.cursor.at(ev_t, dt_ms)` - passing its own exact frame period through, so the motion-tilt filter and the camera's filters agree on how long a frame is. *Why this matters for edits:* `reload_edit` can live-update all three in place (`set_smoothness`/`set_idealize`/`set_tilt`) when only `smoothness`/`path_idealize`/`tilt` changed, without rebuilding the renderer.
- `cprep: Option<CursorPrep>` - decoded cursor sprite set; `None` for non-Enhanced styles (except the plain-OS arrow fallback, see `cursorset::draws_synthetic`).
- `captured: Option<CapturedCursors>` - the recording's captured OS-cursor layer, decoded once (`export::cursor::captured`). `Some` means the REAL cursor can be composited, which is what the LIVE `System` style draws instead of the synthetic arrow; `None` is a pre-layer recording. Built in `new` beside `cprep`, for the same reason: it is edit-independent, so a warm preview must not redo it on every doc change.
- `actions: Vec<ActionEvent>` - action log; used for the spotlight, holds and the hotkey caption.
- `effects: Vec<crate::edit::model::EffectRegion>` - the doc's effect regions (OUTPUT clock, like every `EditDoc` region list), refreshed by `reload_edit`; read by `render_at`, which resolves the Blur and Pixelate ones with `privacy_at` for each screen layer at that layer's own instant (`pose.out_t`, `clip_mix.prev_out_ms`, `mix.hold_ms`) before the engine runs, and by `fx_passes`, which resolves the Highlights (`masks_at`) and the spotlights (`fx_state_at`) at `pose.out_t`, while `actions` beside it is read at `pose.ev_t`.
- `captions: Vec<crate::edit::captions::Caption>` - the spoken-caption track, also on the OUTPUT clock and also refreshed by `reload_edit`. *Why only the track has a field:* its look and its two ASR inputs live on `settings.captions` (ADDED-4), and `settings` is already here, so a second field would be a second copy of the same thing.
- `texts: Vec<crate::edit::text::TextItem>` - the animated text items, on the OUTPUT clock like every `EditDoc` list and refreshed by `reload_edit`. Read by `write_words` at `pose.out_t`, together with `settings.ui.accent`, which is the only document-level input their look takes (the four styles are a fixed table in `export/fx/text/text_style.rs`).
- `has_webcam: bool` - whether `webcam.mp4` exists on disk, computed ONCE in `new` via `paths.webcam().exists()` (recording is already finished by render time, so this cannot change - `reload_edit` does not recompute it). Gates the spotlight's "keep camera lit" hole (`fx_state::fx_state_at`'s `has_hole` check) so a recording with no webcam, or a frame where the camera panel isn't visible, never draws an un-dimmed empty rectangle.
- `sw, sh: u32` - screen capture dimensions, after `meta::even_screen` (so both are even). They are also the frame `privacy_at` multiplies a privacy mask's rect fractions and strength by, and the size `veil::apply_nv12` walks.
- `events_ms: u64` - wall-clock offset of event-time 0; `t - events_ms` is the EVENT clock, used for the raw streams (cursor position + sprite, click ripples, hold-driven video FX, captions).
- `clip_mix: ClipMixTrack` - the clip boundary cross-dissolve (`clipmix.md`), built from the RAW document's clip list by `EditState::of` and refreshed by `reload_edit`. It sits next to `map` because it is resolved against it: `walk_plan` calls `clip_mix.resolve(&self.map, fps)` once before the walk, and `step_camera` then reads one window lookup per frame into `FramePose.clip_mix`. Empty (no clips, or no `transition_in_ms`) for every document that has never split a take, and an empty track answers `None` at every instant, so no outgoing clip is ever passed to the engine.
- `grade: Option<GradeParams>` - the project's colour grade, already resolved from `settings.grade` by `EditState::of` and refreshed by `reload_edit`. `fx_passes` hands it to `fx_state::passes`, which attaches it to the frame's `FxState`. *Why a resolved value and not the settings:* the settings are already here on `settings`, but turning them into parameters means a preset-table lookup, and the answer is the same for every frame of the export. *Why on the renderer at all rather than read off `self.settings` in `fx_passes`:* `params_of` returns `None` for the identity, and that `None` is what lets an ungraded export skip the FX pass entirely; deciding it once is what makes that free.
- `video_start: u64` - capture timestamp of frame 0; `t - video_start` is the OUTPUT clock, used for everything that came out of `edit.json` (zoom regions, layout segments, effect regions, camera moves). *Why both are kept:* they differ by ~800 ms on a real recording, so a consumer sampled on the wrong one fires visibly early or late. `EditState::of` also gets `events_ms - video_start` from these two, for the one place a recorded (event-clock) track can still reach the renderer.

### Used by

`exporter::export` (the export loop) and `preview` (the preview engine).

`reload_edit`, `background`, `swap_bg` and the `BG_MESH` constant now live in the sibling `render/bg.rs` (this file was at its line budget when the background gained an asset path). They are still methods on this same `FrameRenderer` - see `docs/api/src-tauri/src/export/render/bg.md`.

## FrameRenderer::for_doc

```rust
pub fn for_doc(paths: &ProjectPaths, doc: &EditDoc, layout: Layout, fps: u32, resolution: Resolution,
    preview_cap: Option<u32>, system: &dyn SystemPort) -> Result<(Self, RenderMeta)>
```

A renderer for an edit that need not be saved. `new` is this with the saved one. The AI director looks at its draft through it (`export/preview/draft.md`).

## FrameRenderer::new

```rust
pub fn new(paths: &ProjectPaths, layout: Layout, fps: u32, resolution: Resolution, preview_cap: Option<u32>,
    system: &dyn SystemPort) -> Result<(Self, RenderMeta)>
```

Loads the edit doc and event log, resolves all per-export setup, and returns both the renderer and the metadata the caller needs to spawn decoders. The `edit.json`-derived state (settings, zoom config, layout track, anchored regions, effects) is built via `render_edit::EditState`, shared with `reload_edit` so a warm-preview edit can refresh it in place.

### Inputs (what, and why it is needed)

- `paths: &ProjectPaths` - root of the project folder. *Why:* all asset paths (`events.json`, `actions.json`, `video`, `webcam`, `cursor.json`, `sync.json`, `edit.json`) are derived from it.
- `layout: Layout` - output canvas geometry SEED. *Why:* taken by value; `new` resolves the doc's `aspect` (RATIO) and `resolution` (SIZE) against the true probed source dims via `layout.resolve(...)` before using it, so the caller's own `out_w`/`out_h` are overwritten regardless (the exporter passes `Layout::default()`; the preview engine also passes `Layout::default()` and relies on `preview_cap` to downscale).
- `fps: u32` - capture frame rate. *Why:* passed to `build_timeline` as a last-resort denominator when `sync.json` is absent and no audio duration is available; matches `exporter::export`'s own `capture_fps` (unrelated to the export's OUTPUT frame rate, which comes from `ExportSettings.fps` / `Fps::resolve_hz`).
- `resolution: Resolution` (`export::settings::Resolution`) - the user's chosen export SIZE preset (short-edge px), combined with `aspect`'s RATIO in `Layout::resolve`. *Why a separate param from `aspect`:* export-settings resolution and the doc's own aspect ratio are independent choices (see `ExportSettings`). Preview call sites (`preview::build_renderer`, and the `render_edit` tests) always pass `Resolution::Source` (a no-op) since the export resolution setting only applies to the export build.
- `preview_cap: Option<u32>` - `None` for a full export build (no downscale); `Some(long_edge)` downscales the aspect+resolution-resolved frame to that budget (`Layout::resolve`) for a cheap preview build, scaling `pad_px`/`screen_radius_px` proportionally.
- `system: &dyn SystemPort` - read exactly once, for `os_prefers_dark`, which `settings::theme::resolve_dark` needs to turn a `ThemeMode::System` into a colour decision. *Why a port and not a `Platform`:* this is the ONE OS fact the render depends on, and taking the single port says so - the render cannot reach for a capture or an input stream by accident. *Why it is a parameter at all:* until Batch D this was `crate::platform::resolve_dark(theme)`, a free function reaching into the registry from inside the renderer's constructor. That made the renderer untestable against a chosen theme and hid a platform dependency in the middle of the export, which is the one tree "export is the reference" says must not drift. The composition roots that supply it are `export::preview::with_warm_app` (from `Arc<Platform>` in app state), `export::pipeline::run::run_export`, and the `#[ignore]`d benches, which build their own bundle.

### Returns

`Result<(FrameRenderer, RenderMeta)>`. Errors on `events.json` load failure or `probe_video` failure (video file missing or unreadable).

### Implementation

Encoder, sink and decoders are not made here. `build_timeline` runs before `EditState::of`, which needs `events_ms - video_start`. `edit::seed::load_or_seed` is read once, here. `for_doc` takes `doc.aspect` (resolved into `layout` with `resolution`) and `doc.trim` (carried unresolved in `RenderMeta`) from it.

The screen is probed with `probe_video`. The webcam is probed only when `webcam.mp4` exists and sized by `meta::webcam_size`; with no webcam or a failed probe it is 2x2. The background and webcam probe run in parallel with engine selection and cursor loading, since each takes a noticeable part of startup.

## spans

The take's SOURCE SPANS and the display-switch transition - see `docs/api/src-tauri/src/export/render/spans.md`.

## screen_mix

The nv12 cross-dissolve both a display switch and a clip boundary run through, from `render_at` - see `docs/api/src-tauri/src/export/render/screen_mix.md`.

`FrameRenderer`'s small read-only accessors used only by preview commands outside the renderer (`bg`, `has_webcam`, `click_track`, `events_ms`, `actions`, `resolve_layout`) live in the sibling `accessors.rs` (split out purely for size) - see `accessors.md`.

## fromedit

Reconstructs `ZoomRegion` and `SetLayout` action tracks from a persisted `EditDoc`, the inverse of `edit::seed`. Key items: `regions_from_doc(doc, sw, sh) -> Vec<ZoomRegion>`, `layout_segs_from_doc(doc) -> Option<Vec<ActionEvent>>`.

## step

The per-frame camera step (`reset_camera`, `snap_cursor`, `step_camera` on the two clocks) and `walk_plan`, the one frame-plan walk the exporter, the one-shot preview and `camera_track` share. Moved out of this file at the size cap; see `step.md`.

## composite

The per-frame composite (`Shot`, `render_at`) - see `composite.md`.

## fx_step

The effect passes and the pointer layer - see `fx_step.md`.

## words

The hotkey caption, titles and spoken caption layer - see `words.md`.
