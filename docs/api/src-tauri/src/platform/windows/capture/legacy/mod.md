# src-tauri/src/platform/windows/capture/legacy/mod.rs

MODULE OVERVIEW: The compatibility recording path, kept for the HUD's compatibility toggle and as the automatic fallback when the Media Foundation encoder will not initialize. WGC frames are read back to CPU, pushed through `session::record::recording_session::RecordingSession` at variable rate, and written by `encode::vfr_segments::VfrSegments` through an ffmpeg rawvideo pipe. Slower, and a resized window is cropped or padded instead of scaled, but it records where the GPU path cannot.

`wgc_source` is the frame source; this file is the one function that wires it to a session, a sink and a thread.

Owner's ruling 4 (`docs/cross-platform-architecture.md`): this path stays Windows-only. `CaptureRequest::prefer_compatibility` is a hint other platforms ignore.

## start_ffmpeg

```rust
pub(super) fn start_ffmpeg(
    cfg: VideoStart,
    target_id: Option<&str>,
    video_path: &str,
    dims: (u32, u32),
) -> Result<VideoSink, String>
```

`WgcFrameSource` -> `RecordingSession::run` (VFR) -> `VfrSegments`, on a `"video"` thread. The source and the encoder are both opened at `dims`, the even size `start_video` already worked out. The thread returns a `VideoStopped` rather than a `Result`, collecting the frame count and timestamps BEFORE `stop_and_finalize` so they survive a finalize failure. Before that, `session.hold_last` keeps the last frame on screen up to the Stop.

When `run` ends while `cfg.stop` is still `false`, something other than a user Stop ended it, and `cfg.ended` fires: with `session.failure()` if ffmpeg stopped taking frames, with `DISPLAY_CHANGED` if `session.dimension_mismatch()`, otherwise with `CAPTURE_CLOSED`. A user Stop reaches the same loop exit and must not be reported as an early end.

The list of picture times is made here and shared with the session, so that `VideoSink::frame_times` can read it while the take runs.

### Used by

- `platform/windows/capture/mod.rs` - `start_video`, both when `cfg.legacy` is set and when `GpuRecorder::start` failed.
