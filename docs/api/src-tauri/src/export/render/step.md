# src-tauri/src/export/render/step.rs

The per-frame camera step, moved out of `render/mod.rs` (at the size cap) and given the two clocks the time remap needs (`docs/superpowers/specs/2026-09-13-time-remap-design.md`): `t_clip_abs` feeds the cursor and the raw event streams, `t_out` feeds everything the viewer sees. `walk_plan` is the one walk along a `TimeMap::frame_plan` that the exporter (`pipeline/frame_loop.rs`), the one-shot preview (`preview::compose::walk_to`) and `camera_track` share, which is what keeps the preview's camera the export's.

## FrameRenderer::reset_camera

```rust
pub fn reset_camera(&mut self)
```

Rewinds every piece of FORWARD-ONLY per-frame state so a cached (warm) renderer can be re-used to preview an arbitrary time T by fast-forwarding `step_camera` from the start: a fresh `CameraSim` and `SpotlightSim`, then `snap_cursor`.

**Why the trail is cleared:** the renderer's `trail` gains one entry per stepped frame and each `FramePose` takes a copy, so without clearing it a scrub could draw a streak from the previous target.

## FrameRenderer::step_camera

```rust
pub fn step_camera(&mut self, t_clip_abs: u64, t_out: u32, dt_ms: f32) -> FramePose
```

Advances the camera simulation by one frame of `dt_ms` at output time `t_out`, reading the cursor at absolute clip time `t_clip_abs`, and returns the resolved pose. Cheap: only arithmetic, no I/O. Must be called in ascending order on both clocks because `CameraSim` and the cursor index are stateful.

**Two clocks, since the time remap.** Before it, one absolute `t` produced both `ev_t = t - events_ms` and `out_t = t - video_start`, because the clip clock WAS the export's clock. Cuts and speed spans broke that identity: the viewer's clock (`t_out`, the exported file's time) now runs independently of the recording frame on screen (`t_clip_abs`). Every region list is on the output clock (`edit::remap_doc`), so the layout track, the zoom regions, the camera moves and the simulation take `t_out`; the cursor and the raw event streams take `t_clip_abs - events_ms`. `dt_ms` stays the exact output period, so the camera runs on the output clock and every per-ms filter is untouched by a speed span. `walk_plan` below is the only caller that should compute the pair.

### Inputs (what, and why it is needed)

- `t_clip_abs: u64` - capture wall-clock time of the recording frame on screen, in ms (same epoch as `RenderMeta.video_start`): `video_start + k * 1000 / fps` for recording frame `k`. Only `ev_t = t_clip_abs - events_ms` is derived from it, for the raw event streams.
- `t_out: u32` - output time in ms, `j * 1000 / fps` for output frame `j`; what every `edit.json` region is evaluated at.
- `dt_ms: f32` - the **exact** frame period, `1000 / out_fps` (`OUT_STEP_MS` = 16.666667 on every 60fps path; the exporter computes its own from the settings-resolved rate). *Why a separate argument rather than `t` minus the previous `t`:* `t` is whole milliseconds, because the frame loops build it as `k * 1000 / out_fps` in integer math. Differencing it reads 16/17/17/16 at 60fps, which is a rounding artifact and not a real timing difference - the frames are displayed a uniform 16.667ms apart. Every per-millisecond filter downstream (`follow::damping`, the handoff's velocity carry and clock, `smoothing::Damped2`) would inherit that as a ~3%/frame ripple on tracking speed during a fast pan; on the probe scene it cost `+18%` sweep-only jerk rms before the exact period was plumbed through. `t` keeps its rounded value for everything that LOOKS UP by time (region `winner`, `fit_durations`, ramp `ease` progress) - only the filters use `dt_ms`.

### Returns

`FramePose` with both clocks (`ev_t`, `out_t`), `scene` (possibly camera-shrunk), `cur` (panel-mapped cursor), and `cam` (damped camera).

### Implementation

Calls `self.cursor.at(ev_t)` for the drawn cursor position - `Cursor` now owns its event log outright (built once in `FrameRenderer::new` via `Cursor::new(events, screen, smoothness)`), so `step_camera` just delegates (passing its own `dt_ms` through for the motion lean, so it and the camera filters agree on how long a frame is) instead of replicating the index-advance + exponential low-pass inline the way an earlier version had to when `FrameRenderer` held `cur_idx`/`cur_sx`/`cur_sy`/`cur_primed` alongside a borrowed `Cursor<'a>`. Since 2026-09-14 that position is not a filter output at all but the rest/move path model's (`cursor/path.md`): `CursorSettings::smoothness_at`/`idealize_at` shape the glide between the recording's rests without moving a rest or a click, and change live via `Cursor::set_smoothness`/`set_idealize` in `reload_edit` without rebuilding the renderer. The cursor samples at `ev_t = t - events_ms` (it indexes the raw mouse log); `LayoutTrack::scene_at` and `CameraSim::step` both sample at `out_t = t - video_start`, because the layout segments and zoom regions they hold both come from `edit.json` and are therefore output-time. (`LayoutTrack::scene_at` was sampled at `ev_t` before the one-clock fix, which put every layout switch ~800 ms early in exports; the recorded-action fallback track is now shifted to output time when it is built, in `EditState::of`.) After the camera step, `scene::shown_zoom` lets go of the zoom by the screen panel's own opacity (a camera-only layout is unzoomed, and the dissolve into it eases there instead of snapping at the halfway mark), and `scene::posed_camera` places the webcam: the zoom's webcam action first, then the keyframes over it, picked up from and put down on the pose the action gave (`scene/cam.md`). `self.cfg.target_scale` still feeds `self.sim.step` (the camera framing itself, a separate concern from the webcam action). **Zoom anchors are re-anchored every frame** (`layout::anchor_frame` into `frame_regions`, from this frame's resolved scene) before `sim.step` reads them: a pinned aim lives in canvas coords, and a layout transition or display switch mid-zoom must carry it with the panel - anchoring once at the region's start left the camera zooming into where the content HAD been (2026-09-14). The legacy `camera_shrink` bool is no longer checked here; it is folded into `ZoomSettings::resolved_cam_action` (toggle off resolves to `Stay`, the identity).

**The webcam's keyframes** (`self.cam_moves`, built from `doc.camera_moves` in `EditState::of`) are sampled inside `posed_camera`, against the pose the zoom action has the webcam in on THIS frame, so entering and leaving the keyframes is continuous during a zoom as well as during a layout transition. An empty track, which is what a seeded document has, returns the acted panel untouched.

## FrameRenderer::step_beside

```rust
fn step_beside(&mut self, (t_clip_abs, t_out): (u64, u32), dt_ms: f32, empty: bool) -> FramePose
```

`step_camera` for a frame that may lie in a scene, or beside one while the window comes or goes.

## FrameRenderer::snap_cursor

```rust
pub fn snap_cursor(&mut self)
```

Rewind the cursor's raw index and lean, the trail, and the looks' slow follower so the far side of the cut starts clean. `walk_plan` calls it when the plan jumps across a cut: the viewer never saw the frames in between, so a trail or a lean carried across the splice would read as the cursor sliding on its own. The camera keeps its state (a cut is a cut; the camera continuing its move across it is what every editor does). A speed-span skip is not a cut and does not snap.

## FrameRenderer::walk_plan

```rust
pub fn walk_plan(&mut self, video_start: u64, fps: u64, plan: &[u64], last_j: usize, dt_ms: f32,
                 f: impl FnMut(&mut FrameRenderer, usize, u64, &FramePose) -> bool) -> Option<FramePose>
```

Resolves the clip dissolve track first (`self.clip_mix.resolve(&self.map, fps)`, `clipmix.md`): the windows open on PLAN indices, so the fps has to be known, and this walk is the only place that knows it. It is idempotent and costs one pass over the map's segments per walk. **A bare `step_camera` outside a walk therefore carries whatever the LAST walk resolved** - at a different fps, or none at all. The two callers that step without walking (`preview_track::preview_layout` and `render_edit`'s `#[ignore]`d bench sweep) read only `pose.scene` and `pose.cam`, so it costs them nothing, and `preview::compose::walk_to`'s empty-plan early return is a document with no frames to dissolve between. A future caller that wants `pose.clip_mix` has to walk.

Warm up over the recording frames before the first kept one (each stepped at output time 0, so the camera settles into the state output frame 0 needs on the cursor's real pre-trim path), then step every output frame `j` of `plan` through `last_j` inclusive, calling `f(renderer, j, k, pose)` after each step; `f` returning false stops the walk. Snaps the cursor on the entries of `TimeMap::plan_boundaries(fps)`, taken once before the loop and tested with `binary_search(&j)` - the question asked on the PLAN, so a cut or a non-contiguous clip join snaps on the entry that opens it and a speed-span edge does not. Asking `crosses_boundary` on output ms, as this did, snapped one entry late wherever a segment's output length was fractional; the list also never contains 0, so no `j > 0` guard is needed. Returns the last pose stepped (`None` for an empty plan). The exporter decodes and composites inside `f`; the preview passes a no-op and takes the returned pose; `camera_track` collects a sample per call.

It also places the clicks on the output clock for the looks (`place_clicks`), and sets `pose.cut` inside a change-over (`LookState::leaves`).

Fingerprint: for a doc with no cuts and no speed spans the plan is `k_in ..= k_last`, `t_out == t_clip`, and the sequence of `step_camera` calls is exactly the old loop's, so an untrimmed export's frames and its `camera_track` are byte-identical to before. A TRIMMED doc differs in the warm-up only: those frames used to be stepped at their own clip time, they are stepped at output time 0 now, which is the state the first kept frame needs.

In a scene the clock of the pointer stands still where the recording left it. Its times lie after the end of the recording, and the pointer would otherwise be at its last place when the window comes back.
