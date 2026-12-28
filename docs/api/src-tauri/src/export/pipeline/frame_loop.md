# src-tauri/src/export/pipeline/frame_loop.rs

One run through the frames of a plan: decode, draw and hand on. The export and the playing preview both use it, so both draw the same pictures. The decoders are in `film_pipes.md`.

## Cancelled

```rust
#[derive(Debug)]
pub struct Cancelled;
```

The error of a stopped run ("the export was cancelled"). `run_export` reports it as a cancellation, not a failure; the player ignores it.

## Cancelled::fmt

```rust
fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
```

The message above.

## Sink

```rust
pub trait Sink
```

Where finished pictures go: the encoder for an export, the JPEG packers for the player.

## Sink::send

```rust
fn send(&self, j: usize, frame: Rendered) -> bool
```

Takes output frame `j`. False once nobody takes pictures any more, which stops the run.

## Sink::wants

```rust
fn wants(&self, _j: usize) -> bool
```

True by default. A picture that would arrive too late is not drawn; it is still decoded and walked through.

## Timing

```rust
#[derive(Default)]
pub struct Timing { pub dec: u128, pub comp: u128, pub send: u128 }
```

Microseconds spent decoding, compositing and handing on, for `exporter_report::log_timing`.

## Job

```rust
pub struct Job<'a> { pub plan: &'a [u64], pub spans: &'a [ClipSpan], pub dec: ClipDecode,
    pub clock: Clock, pub want: Pixels, pub from: usize, pub stop: &'a AtomicBool }
```

What to run. `from` is the first frame that is drawn; everything before it is only walked through, so that the camera and the pointer arrive as they would have.

## Job::base

```rust
fn base(&self) -> u64
```

The recording frame the decoders start at: 0 for a run from the beginning, else `run_up` before frame `from`.

0 when the film starts in a scene: there is nothing to run up to.

## Job::seek_ms

```rust
pub fn seek_ms(&self) -> Option<u64>
```

`base` in ms, or `None` when it is 0, so a run from the start never seeks.

## run

```rust
pub fn run(r: &mut FrameRenderer, pipes: &mut Pipes, job: &Job,
    prime: impl FnOnce(&mut FrameRenderer, &FramePose) -> (Held, Held),
    sink: &impl Sink, done: impl FnMut(usize)) -> Result<(u64, Timing)>
```

Rides `FrameRenderer::walk_plan`, which steps the camera once per output frame. `prime` is asked once, at the first drawn frame when it is not frame 0, for the pictures that were on screen before it. `done` is called after each handled frame. Returns how many frames were sent and the time spent. A decode or render error comes back after the walk stops; a sink that refuses only stops it.

## Went

```rust
enum Went { Drawn, Skipped, Refused }
```

What happened to one frame.

## frame

```rust
fn frame(r, pipes, job, cursor, sink, (j, pose), timing) -> Result<Went>
```

One output frame:

1. Before anything is decoded, keep the picture a change-over leaves (`pose.cut`), if the card does not have it.
2. At a clip join (`plan_walk::join_at`), latch the outgoing frame, and rewind only if the plan goes backwards.
3. Advance the pipes by the cursor's `decodes_needed` and feed the background.
4. If the sink wants it, call `render_at`. `latched` is passed only when `clip_held`'s number equals `clip_mix.prev_clip`, and the display switch frame only when its span equals `mix.prev_span`.
5. Latch this frame for a coming display switch (`pose.hold`), after the render; the copy is the raw decode.
6. Send the picture to the sink.

For a frame of a scene (`pose.empty`) nothing is decoded and no join is looked for; what was held stays held, so that the window can melt out of the last picture. Before the first decoded picture a black one stands in for it, which the scene never shows.
