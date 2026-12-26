# src-tauri/src/export/pipeline/exporter.rs

The export from start to finish: build the renderer, start the sound, start the encoder and decoders, run the frame loop, join sound and picture into `final.<ext>`.

## DEPTH

```rust
const DEPTH: usize = 6;
```

Channel and buffer pool depth of the decode pipes.

## GIF_MAX_FPS

```rust
const GIF_MAX_FPS: u64 = 50;
```

A GIF counts delays in hundredths of a second and players slow anything under two of them down.

## Cancelled

```rust
#[derive(Debug)]
pub struct Cancelled;
```

The error of a cancelled export ("the export was cancelled"). `run_export` recognises it and reports cancellation, not failure.

## Cancelled::fmt

```rust
fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
```

The message above.

## open_pipes

```rust
fn open_pipes(paths: &ProjectPaths, r: &FrameRenderer, meta: &RenderMeta, out_fps: u64) -> Result<frame_loop::Pipes>
```

Spawns the screen pipe (never seeked), the webcam pipe when `webcam.mp4` exists, and the background video pipe when the background is a video. A background that fails to open is logged and its still first frame stays.

## export

```rust
pub fn export(paths: &ProjectPaths, settings: ExportSettings, system: &dyn SystemPort, stop: &AtomicBool, on_progress: impl Fn(u8)) -> Result<Vec<String>>
```

Renders the recording into `paths.folder/final.<ext>`.

### Inputs

- `paths` - the project folder.
- `settings` - resolution, frame rate, quality (CRF) and format.
- `system` - `primary_refresh_hz` for the capture rate, and `os_prefers_dark` through the renderer.
- `stop` - set it to cancel; it is checked before every frame.
- `on_progress` - called with 0..=100 when the percentage changes.

### Returns

Warnings about things left out: an unreadable sound track, a webcam that failed. Errors on any failure, including `Cancelled`.

### Implementation

1. `capture_fps` is the display refresh, at most 60. The output rate is `settings.fps.resolve_hz(capture_fps)`, at most 50 for GIF.
2. `FrameRenderer::new` without a preview cap, then `TimeMap::frame_plan`. An empty plan is refused ("everything is cut - there is nothing to export") before anything else starts.
3. `Sound::start` begins making the sound beside the frames. The audio shift counts from `audio_origin_q`, the frame-floored time of the earliest source frame the plan uses, not of its first entry, because reordered clips can open on a later frame than a clip that plays after them. The length is the plan's.
4. `Draft` names `tmp_export.<ext>` and deletes it when the export ends, however it ends. `ExportSink` takes NV12 for MP4 and WebM and BGRA for GIF, on the `Encoder` thread.
5. `open_pipes`, then `frame_loop::run`.
6. `Encoder::finish`, `Pipes::close` (its webcam warning is added), `exporter_report::log_timing`, and `audio_mux::join`, which replaces `final.<ext>` only with a finished file.

The screen decode is rate-converted by ffmpeg to the output rate, so output frames pull decoded frames 1:1.

Changes to this path should leave a recording's decoded frames unchanged: compare `ffmpeg -v error -i final.mp4 -an -f framemd5 -` before and after.

## preview_frame_bench

```rust
#[test]
#[ignore]
fn preview_frame_bench()
```

Renders one frame of the recording in `TCURSOR_REC` at `TCURSOR_MS` (default 1500, source time) through `render_preview` and writes `%TEMP%/tcursor-preview-frame.png`. No video encoder is used, so it is safe to run while recording.

## export_bench

```rust
#[test]
#[ignore]
fn export_bench()
```

A full export of `TCURSOR_REC` with default settings, printing the time taken:

```
TCURSOR_REC=C:\path\to\a\recording cargo test export_bench -- --ignored --nocapture
```
