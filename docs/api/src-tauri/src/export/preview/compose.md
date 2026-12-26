# src-tauri/src/export/preview/compose.rs

The one-frame compositor behind every preview command: resolve the instant the caller asked for, walk the camera to it, decode the screen frame (and, inside a clip dissolve or a mid-take display switch, the outgoing one), then hand the lot to `FrameRenderer::render_at`. Split out of `mod.rs` in Batch 4 (clips), when the dissolve took that file to 291 lines against a 280 budget; `mod.rs` keeps the Tauri commands, the warm-cache entry points and the wire encoders, and imports `composite_frame` from here, re-exporting `PreviewAt` and `at_instants` so callers still spell them `crate::export::preview::PreviewAt`. The sibling `preview_track.rs`, `segments_audio.rs` and `segments_webcam.rs` were split off the same file for the same reason.

**Why the preview is addressed by OUTPUT time.** A clip list can reorder the recording, and after a reorder one source instant can be shown twice: `TimeMap::out_of` answers with the FIRST showing, so a playhead resting in the second one used to fetch the first - the wrong overlays, the wrong camera, the wrong dissolve. The editor's stage already computes `tOut` for every tick (`useStageEngine.ts`), so the command takes the instant it actually wants and resolves the source instant with `clip_of`. Inside a segment `clip_of(out_of(t)) == t`, so an unsplit project's paused frame does not move (pinned by `an_output_instant_round_trips_inside_a_segment`).

## PreviewAt

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewAt { Clip(u32), Out(u32) }
```

Which clock the caller is speaking in. `Out(o)` is the editor's output time, what the `preview_frame` command takes since Batch 4. `Clip(t)` is source time, for callers with no timeline to speak from: `preview_frame_bench` passes it because it measures a decode at a source instant. `render_preview` (the uncached entry point) takes a `PreviewAt` and lets its caller choose, so `tests/privacy_masks.rs` can ask for `Out(1200)` to land a frame inside a clip dissolve.

## at_instants

```rust
pub fn at_instants(map: &TimeMap, at: PreviewAt) -> (u32, u32)
```

Resolves a `PreviewAt` into the `(out_ms, clip_ms)` pair the rest of the frame needs: `out_ms` drives `walk_to` (the camera, the overlays, the dissolve), `clip_ms` is where the screen decoder seeks. `Clip(t)` answers `(map.out_of(t), t)`, exactly what `walk_to` used to compute for itself; `Out(o)` answers `(o, map.clip_of(o))`. Tests: `compose_tests.rs`, all three shapes, including the reordered `clips_fixture` where `Out(0)` resolves to source 6000 and `Clip(750)` still answers with the first showing at 5250.

## latched_ms

```rust
fn latched_ms(map: &TimeMap, prev_out_ms: u32, fps: u64) -> Option<u32>
```

The source instant of the frame the EXPORT latched at a clip join, from the `ClipMix::prev_out_ms` the pose carries. `None` when the plan is empty (everything cut), which cannot happen while a pose carries a `clip_mix`.

**Why not `clip_of(prev_out_ms)` (controller ruling B4-R16).** `decode_screen` seeks with `-ss` before `-i`, so ffmpeg returns the first frame whose pts is at or AFTER the seek. `prev_out_ms` is one millisecond before the window opens and almost never sits on a frame, so `clip_of` of it lands on the frame after the one the export holds, and when the outgoing clip runs to the end of the recording there may be no frame at or after it at all - the decode fails and the paused frame silently shows no dissolve. The export's latch is `plan[j_prev]` with `j_prev = prev_out_ms * fps / 1000` (the same integer division `walk_to` uses for `j_target`; for a window opening at plan index P it is exactly P - 1), and the instant that lands ON that frame is `plan[j_prev] * 1000 / fps`, which Task 2 proved frame exact. Worked on the shared `clips_fixture` at 10 fps: the second clip opens at plan index 49, so `prev_out_ms` is 4899, `j_prev` is 48, `plan[48]` is 89 and the answer is 8900 ms. Worked on an in-order split (full 2507 ms, clips 0..1210 and 1210..2507) at 60 fps, where the join is not frame aligned in milliseconds: the first clip ends on an inner join so its frames are 0..72 (`ceil(1210 * 60 / 1000) - 1`), the window opens at plan index 73 = 1216 ms, `prev_out_ms` is 1215, `j_prev` is 72, `plan[72]` is 72 and the answer is 1200 ms - where `clip_of(1215)` would have said 1215 and ffmpeg would have handed back frame 73. Both are pinned in `the_outgoing_frame_is_the_one_the_export_latched_not_the_one_after_it`, `fps` being a parameter so the pins can be worked by hand at 10 fps instead of `OUT_FPS`.

## shown_ms

```rust
fn shown_ms(map: &TimeMap, at: PreviewAt) -> u32
```

The recording moment whose picture a preview frame shows. For `Out(o)` it is the moment of the export's own frame at `o` (`latched_ms`, which rounds down to a frame of the plan), so the paused picture is the one the export writes and not the frame after it. `Clip(t)` is taken as it is.

## frame_or_last

```rust
fn frame_or_last(film: &Path, at_ms: u64, buf: &mut [u8], open: impl Fn(u64) -> Result<RawDecoder>) -> Result<bool>
```

Reads the frame at `at_ms`, or the last frame before it when the film has none there. A film often ends a little before the recording does (the webcam by up to a few hundred ms), and the export holds the last frame then. It looks 200 ms before the end of the film first, then 2 s. `false` when there is no frame at all.

## walk_to

```rust
pub(crate) fn walk_to(r: &mut FrameRenderer, video_start: u64, out_ms: u32) -> FramePose
```

Step the camera along the renderer's frame plan up to the output frame `out_ms` falls in (`out_ms * OUT_FPS / 1000`, clamped to the last plan entry), through `FrameRenderer::walk_plan` with a no-op body, so the one-shot preview frame's camera, spans, display-switch mix and clip mix are exactly the export's at that frame. It takes OUTPUT ms since Batch 4 and no longer calls `out_of` itself; `at_instants` did that conversion for the whole frame, so there is one answer to which instant is being drawn instead of two. With everything cut there is no plan and the camera is stepped once at output time 0 instead.

## decode_screen

```rust
fn decode_screen(paths: &ProjectPaths, meta: &RenderMeta, time_ms: u32, buf: &mut [u8]) -> Result<()>
```

Seek-decodes one screen frame at `time_ms` (source time) into `buf` as nv12 at the renderer's own crop. When the video ends before `time_ms` it gives the last frame (`frame_or_last`). Factored out because `composite_frame` decodes up to THREE frames: the one at `time_ms`; the frame at `SpanMix::hold_ms` when the instant is inside a mid-take display switch; and, inside a clip dissolve, the frame `latched_ms` names. Each of those extra ones is the picture the EXPORT holds at that instant, so a ghost image in a paused preview frame is the export's own. Only the first is fatal: the other two drop their dissolve rather than fail the scrub, since only the export treats a screen decode as a deliverable.

## decode_webcam

```rust
fn decode_webcam(paths: &ProjectPaths, meta: &RenderMeta, time_ms: u32) -> Option<Vec<u8>>
```

The webcam picture at recording time `time_ms` (the file is read at `video_start + time_ms`), as nv12 at the export's own `meta.webcam_w` by `meta.webcam_h`. `None` without a webcam file or when it holds no frame at all; a decode error is logged and gives `None` too, so a broken webcam file never costs the whole preview frame.

## latched_frame

```rust
fn latched_frame(map: &TimeMap, meta: &RenderMeta, paths: &ProjectPaths, pose: &FramePose) -> Option<Vec<u8>>
```

The outgoing clip's latched frame, for the paused frame's clip cross-dissolve: the picture the export's frame loop holds in `Pipes::clip_held`. `None` when the pose carries no `clip_mix` (every frame outside a dissolve window), when the plan is empty, or when the outgoing frame will not decode; otherwise the NV12 frame decoded at the instant `latched_ms` names for `ClipMix::prev_out_ms`.

**It returns the frame unblended and unmasked.** Both blends live in `FrameRenderer::render_at` (`render/composite.md`): it masks this frame with the privacy masks live at `prev_out_ms` and blends it under the incoming frame over `pose.scene.src` for both rects at `ClipMix::alpha`, which is the INCOMING clip's weight and runs on `camera::ease` (ruling B4-R1) because Task 3 resolved it that way; nothing here evaluates a curve. So the export and the paused preview run the same masking and blending code and differ only in where the latched frame comes from.

Where the export already HOLDS the outgoing frame (Task 2 latches it at every join) the preview renders one instant and holds nothing, so it decodes that frame on the spot: one extra ffmpeg seek, and only on the frames inside a dissolve window. A failed decode is logged (`[PREVIEW] outgoing clip frame at ...`) the way the webcam failure beside it is and the dissolve is dropped for that frame (`None`), rather than being swallowed by an `.ok()`.

## composite_frame

```rust
pub(super) fn composite_frame(renderer: &mut FrameRenderer, meta: &RenderMeta, paths: &ProjectPaths, at: PreviewAt) -> Result<Vec<u8>>
```

One finished BGRA frame at `at`, for `render_preview` (which passes on whichever `PreviewAt` its caller gave it) and the `preview_frame` command (which passes `Out`).

1. `reset_camera`, then `at_instants` for the output instant and `walk_to(out_ms)` for the pose.
2. `decode_screen` at `shown_ms` into the screen buffer, left raw; then `latched_frame` for the clip dissolve's outgoing frame (`None` outside a dissolve window).
3. `pose.mix` (a mid-take display switch) decodes its own held frame at `clip_of(hold_ms)`. This one goes through `clip_of` because `SpanMix::hold_ms` is already the held frame's own output instant, not one millisecond before a join.
4. `decode_webcam` at the same moment.
5. `render_at(&pose, Shot { screen, held, latched, webcam }, Pixels::Bgra)`: each screen layer is masked at its own instant and blended inside the renderer.

**What is pinned and what is not.** The instants are unit tested (`at_instants`, `latched_ms`); the body needs a real recording, ffmpeg and a GPU, so the dissolve is held end to end by `a_clip_dissolve_keeps_the_latched_frame_masked_after_the_region_ends` in `tests/privacy_masks.rs`, which renders the paused frame at `PreviewAt::Out(1200)` and a real export and checks that a frame frozen from inside a blurred range is still blurred (`veil.md`). Whether the paused frame and the export's frame are the same PICTURE is the owner's look pass.

**The source pin.** `the_paused_dissolve_decodes_the_latched_frame_and_hands_it_to_composite_at` in `compose_tests.rs` reads this file's own text in the shape of `fx_seam_tests.rs`: `latched_frame` finds the latched instant (`latched_ms`) before it decodes (`decode_screen`), never reaches for `clip_of` (the B4-R16 regression) and never blends; `composite_frame` calls it and passes `latched.as_deref()` to the renderer. It also reads `render/composite.rs` to check that the clip blend there still runs on the incoming clip's weight, `m.alpha`, since that blend moved out of this file.

**Rendered tests.** `take_tests.rs` makes a one second take with ffmpeg and compares real frames: past the end of the video and of the webcam, between two frames, and after settings changed.
