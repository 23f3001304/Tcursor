# src-tauri/src/export/pipeline/exporter.rs

The export from start to finish: build the renderer, start the sound, start the encoder and decoders, run the frame loop, join sound and picture into `final.<ext>`. The loop is in `frame_loop.md` and the decoders are in `film_pipes.md`. `Cancelled` comes from `frame_loop` and is re-exported here.

## GIF_MAX_FPS

```rust
const GIF_MAX_FPS: u64 = 50;
```

A GIF counts delays in hundredths of a second and players slow anything under two of them down.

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
- `on_progress` - called with 0..=100 when the percentage changes. When shapes of objects have to be found first, that is the first half.

### Returns

Warnings about things left out: an unreadable sound track, added sounds that could not be made, a webcam that failed, an object that was not found. Errors on any failure, including `Cancelled`.

### Implementation

0. `objects::ahead::for_export` finds the shapes that are missing.
1. `capture_fps` is the display refresh, at most 60. The output rate is `settings.fps.resolve_hz(capture_fps)`, at most 50 for GIF.
2. `FrameRenderer::new` without a preview cap, then `TimeMap::frame_plan`. An empty plan is refused ("everything is cut - there is nothing to export") before anything else starts.
3. `Sound::start` begins making the sound beside the frames. The audio shift counts from `audio_origin_q`, the frame-floored time of the earliest source frame the plan uses, not of its first entry, because reordered clips can open on a later frame than a clip that plays after them. The length is the plan's. The sounds that were added to the film come in as one more file (`added_sound`).
4. `Draft` names `tmp_export.<ext>` and deletes it when the export ends, however it ends. `ExportSink` takes NV12 for MP4 and WebM and BGRA for GIF, on the `Encoder` thread.
5. `Pipes::open`, then `frame_loop::run` with the `Encoder` as its sink, drawing every frame from the first.
6. `Encoder::finish`, `Pipes::close` (its webcam warning is added), `exporter_report::log_timing`, and `audio_mux::join`, which replaces `final.<ext>` only with a finished file.

The screen decode is rate-converted by ffmpeg to the output rate, so output frames pull decoded frames 1:1.

Changes to this path should leave a recording's decoded frames unchanged: compare `ffmpeg -v error -i final.mp4 -an -f framemd5 -` before and after.

## added_sound

```rust
fn added_sound(paths: &ProjectPaths, meta: &RenderMeta, map: &TimeMap, format: Format, fps: u64) -> (Option<PathBuf>, Option<String>)
```

The file with the added effects and music on the clock of this export (`sound/film/keep.md`), or a warning when it could not be made. A GIF has no sound, so nothing is made for it.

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
