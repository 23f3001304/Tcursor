# src-tauri/src/export/pipeline/film_pipes.rs

The decoders that feed one run through a frame plan (screen, webcam, background video) and what a run keeps between frames. The export and the player both use them, through `frame_loop::run`.

## DEPTH

```rust
const DEPTH: usize = 6;
```

Channel and buffer pool depth of the decode pipes.

## Held

```rust
pub type Held = Option<(usize, Vec<u8>)>;
```

A screen picture of an earlier clip or span that is still blending out, with that clip's or span's number. The number is checked before use, so a stale picture is never blended.

## Pipes

```rust
pub struct Pipes { pub spipe: ScreenPipe, pub wpipe: Option<WebcamPipe>, pub bgpipe: Option<BgPipe>,
    pub last_webcam: Option<Vec<u8>>, pub wc_fail: Option<String>, pub wc_frames: u64,
    pub held: Held, pub clip_held: Held }
```

The three decoders, the last webcam picture and the webcam failure that `webcam_warning` reads at the end.

`held` is the last screen frame of the span before a mid-take display switch, which the switch's cross-dissolve blends from. `clip_held` is the last screen frame of the outgoing clip, for a clip's `transition_in_ms`. Both are raw decodes: `FrameRenderer::render_at` masks them when it uses them, so a mask is never applied twice.

## Pipes::open

```rust
pub fn open(paths: &ProjectPaths, r: &FrameRenderer, meta: &RenderMeta, job: &Job) -> Result<Pipes>
```

Starts the decoders so that frame `job.from` of the plan is next. The screen and webcam seek to `job.seek_ms()`; the background video starts at the output time of `job.from`. A background that fails to open is logged and its still first frame stays.

## Pipes::advance

```rust
pub fn advance(&mut self, video: &Path) -> Result<()>
```

Decodes one recording frame on the screen pipe, which holds it, and one on the webcam pipe. The previous webcam buffer goes back to its pool. A webcam that has ended keeps its last picture, and a webcam error is stored for the warning. A screen that produces nothing is an error.

## Pipes::feed_bg

```rust
pub fn feed_bg(&mut self, r: &mut FrameRenderer)
```

Swaps one background video frame into the renderer. It is called once per output frame, because the background runs on the output clock. If the stream ends early it is dropped and its last frame stays.

## Pipes::close

```rust
pub fn close(self) -> Result<Option<String>>
```

Joins the decoders. A screen decode error is an `Err`, a background error is logged, and the webcam's outcome comes back as `webcam_warning`'s text.

## Pipes::latch_clip

```rust
pub fn latch_clip(&mut self, prev_clip: usize)
```

Copies the screen pipe's held frame into `clip_held`. It is called at every clip join, also a forward one, which replaces no decoder and would otherwise walk past the frame the dissolve needs.

## Pipes::rewind

```rust
pub fn rewind(&mut self, d: &ClipDecode, clock: &Clock, first_k: u64) -> Result<u64>
```

Restarts the screen and webcam decoders for a clip that goes backwards, and returns the source frame the new stream starts at, for `PlanCursor::rebase`. The seek is `run_up` before `first_k`: a seek begins with the first picture after the instant, while the frame on screen then is the last one before it. The new screen pipe is spawned before the old one is joined. The background pipe is not restarted.

## Pipes::rewind_webcam

```rust
fn rewind_webcam(&mut self, d: &ClipDecode, clock: &Clock, seek: u64)
```

Restarts the webcam at `video_start + seek`. It never fails the run: an error goes into `wc_fail` and the camera stays frozen on `last_webcam`.

## Clock

```rust
pub struct Clock { pub video_start: u64, pub out_fps: u64 }
```

Where the recording starts and the frame rate of the run.

## Clock::run_up

```rust
pub fn run_up(&self, first_k: u64) -> u64
```

The frame decoding starts at to be sure of having frame `first_k`: half a second earlier.

## ClipDecode

```rust
pub struct ClipDecode { pub video: PathBuf, pub webcam: Option<PathBuf>, pub screen_bytes: usize,
    pub screen_crop: Option<(u32, u32)>, pub wc_dims: (u32, u32) }
```

What it takes to start a decoder again: the source files and the decode shapes. `webcam` is `None` when there is no webcam file, so a recording with no camera never gets one at a clip join.

## ClipDecode::of

```rust
pub fn of(paths: &ProjectPaths, meta: &RenderMeta) -> ClipDecode
```

Reads it off the project's paths and the renderer's `meta`.

## ClipDecode::screen

```rust
pub fn screen(&self, clock: &Clock, seek: Option<u64>) -> Result<ScreenPipe>
```

A screen pipe at the run's frame rate, from `seek` ms if given.

## ClipDecode::camera

```rust
pub fn camera(&self, film: &Path, clock: &Clock, at: u64) -> Result<WebcamPipe>
```

A webcam pipe from `at` ms of the webcam file.
