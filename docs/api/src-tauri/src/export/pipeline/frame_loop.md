# src-tauri/src/export/pipeline/frame_loop.rs

The exporter's per-frame loop, moved out of `exporter.rs` (at the size cap) when the time remap replaced "every recording frame between the trim bounds" with "every output frame of the plan". A private child module of `exporter` (`#[path]`), so it shares `exporter_report`.

## Pipes

```rust
pub(super) struct Pipes { pub spipe: ScreenPipe, pub wpipe: Option<WebcamPipe>, pub bgpipe: Option<BgPipe>,
    pub last_webcam: Option<Vec<u8>>, pub wc_fail: Option<String>, pub wc_frames: u64,
    pub held: Option<(usize, Vec<u8>)>, pub clip_held: Option<(usize, Vec<u8>)> }
```

`held` is the last screen frame of the span before a mid-take display switch, with that span's index: what the switch's cross-dissolve blends FROM (`render::spans`). The loop latches it on the one output frame `FramePose::hold` names - copied while the decode buffer is still borrowed, stored after the composite releases it - and only uses it while `FramePose::mix` names that same span, so a cut that skipped the latch frame drops the dissolve instead of blending a stale picture. `None` all take long for a recording that never switched display, which costs that (overwhelmingly common) case nothing. **The latch is the RAW decode:** it is copied before any dissolve or mask, and `FrameRenderer::render_at` masks it with the privacy masks live at `mix.hold_ms` when it uses it (`composite.md`), so a mask is never applied to it twice.

`clip_held` is the same idea one level up: the last screen frame of the OUTGOING clip, with that clip's index, latched by `latch_clip` at EVERY clip join, whether or not that join respawns anything. It is what a clip's `transition_in_ms` dissolve blends from, and the dissolve wants it at a forward join as much as at a backwards one, which is why the latch does not live inside `rewind`. It too is raw: the loop hands it to `render_at`, which masks it at `clip_mix.prev_out_ms`; the engine blends it.

The loop owns no dissolve buffer: masking and blending happen in `render_at` and the engine.

The three decoders plus the held webcam frame and the webcam failure bookkeeping that `webcam_warning` reads after the loop. `advance` decodes ONE recording frame on the screen pipe (which then holds it) and the webcam pipe (holding its latest frame; a shorter webcam stream freezes on its last). `feed_bg` pulls one background-video frame per OUTPUT frame: the background runs on the output clock, so its frame index is the output frame index.

## Timing

```rust
pub(super) struct Timing { pub dec: u128, pub comp: u128, pub send: u128 }
```

Microseconds spent decoding, compositing and waiting on the encoder channel, for `exporter_report::log_timing`.

## Pipes::advance

```rust
fn advance(&mut self, video: &Path) -> Result<()>
```

Decodes one recording frame on the screen pipe, which holds it, and one on the webcam pipe. The previous webcam buffer goes back to its pool; a webcam that has ended keeps its last picture, and a webcam error is stored for the warning.

## Pipes::feed_bg

```rust
fn feed_bg(&mut self, r: &mut FrameRenderer)
```

Swaps one background video frame into the renderer. If the stream ends early it is dropped and its last frame stays.

## Pipes::close

```rust
pub fn close(self) -> Result<Option<String>>
```

Joins the decoders. A screen decode error is an `Err`; a background error is logged; the webcam's outcome comes back as `webcam_warning`'s text.

## Pipes::latch_clip

```rust
fn latch_clip(&mut self, prev_clip: usize)
```

Copies the screen pipe's currently held frame into `clip_held` under the outgoing clip's index. Called at EVERY clip join, before anything else happens at it, because a forward join replaces no decoder and would otherwise walk past the frame the dissolve needs without keeping it.

The latch is unconditional. It costs one screen-frame copy per join, a handful over a whole export, and the alternative is threading the clip list and its transitions down into the loop to find out whether this join happens to want one.

## Pipes::rewind

```rust
fn rewind(&mut self, d: &ClipDecode, clock: &Clock, first_k: u64) -> Result<u64>
```

Restarts the screen and webcam decoders for a clip that goes BACKWARDS (`ClipJoin::respawn`, `plan_walk.md`) and returns the source frame the new stream starts at, for `PlanCursor::rebase`. Forward joins are decoded through like cuts.

The seek is half a second (`out_fps / 2` frames) before `first_k`: a seek begins with the first picture AFTER the instant, while the frame on screen at that instant is the last one before it. The new screen pipe is spawned before the old one is joined, so a failure leaves the old one in place. The background pipe is not restarted; it runs on the output clock.

## Pipes::rewind_webcam

```rust
fn rewind_webcam(&mut self, d: &ClipDecode, clock: &Clock, seek: u64)
```

Restarts the webcam at `video_start + seek`. It never fails the export: a failed spawn or join goes into `wc_fail`, and the panel then keeps `last_webcam`, frozen. A recording without a webcam is left alone.

## Clock

```rust
pub(super) struct Clock { pub video_start: u64, pub out_fps: u64 }
```

## ClipDecode

```rust
pub(super) struct ClipDecode { pub video: PathBuf, pub webcam: Option<PathBuf>, pub screen_bytes: usize,
    pub screen_crop: Option<(u32, u32)>, pub wc_dims: (u32, u32), pub depth: usize }
```

Everything a respawn needs that the loop does not otherwise carry: the two source files and the decode shapes the exporter worked out once, before the first spawn. The loop gets one of these by reference for the whole export, because every clip decodes the same files at the same size; only the seek changes. `webcam` is an `Option` and is `None` when `paths.webcam()` does not exist, which is the same test the exporter's own first spawn makes: a recording with no camera must not acquire one at a clip boundary.

## run

```rust
pub(super) fn run(r: &mut FrameRenderer, pipes: &mut Pipes, plan: &[u64], spans: &[ClipSpan], dec: &ClipDecode,
                  video: &Path, clock: &Clock, want: Pixels, encoder: &Encoder, stop: &AtomicBool,
                  on_progress: &impl Fn(u8)) -> Result<(u64, Timing)>
```

Rides `FrameRenderer::walk_plan`, which steps the camera once per output frame. For each frame:

1. Stop with `Cancelled` if `stop` is set.
2. At a clip join (`plan_walk::join_at`), latch the outgoing frame, and rewind only if the plan goes backwards.
3. Advance the pipes by the cursor's `decodes_needed` and feed the background.
4. Call `render_at` with the held screen and webcam pictures. `latched` is passed only when `clip_held`'s index equals `clip_mix.prev_clip`, and the held display-switch frame only when its span equals `mix.prev_span`, so a stale latch is never blended.
5. Latch this frame for a coming display switch (`pose.hold`); the copy is the raw decode.
6. Send the result to the encoder and report progress.

A decode or render error is returned after the walk stops; a closed encoder only stops it, and `Encoder::finish` says why. Returns the frames sent and the time spent decoding, rendering and waiting for the encoder.
