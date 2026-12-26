# src-tauri/src/encode/mod.rs

MODULE OVERVIEW: The `encode` module owns the boundary between raw captured frames and the on-disk video file. It defines a push-based abstraction (`FrameSink`) that decouples the recording loop from any particular encoder backend, then provides the production implementation that pipes BGRA pixel data into a child `ffmpeg` process. `frame_sink` defines the trait and a test double; `ffmpeg_encoder` implements that trait (real-time H.264 recording); `vfr_segments` wraps that real-time VFR sink so a recording pause leaves no gap in the video's own PTS; `export_sink` is the export's ffmpeg process and `ffmpeg_args` its pure, unit-tested arguments for MP4/H.264, WebM/VP9 and GIF. A hardware-first H.264 encoder probe (`prewarm`) runs at app startup and caches its result, so the first recording pays no extra latency. The primary entry points for callers are `VfrSegments::new` (real-time recording, legacy path) and `ExportSink::new` (the export).

## export_sink

The export's encoder process: `ExportSink::new`, `push`, `finish` (`export_sink.md`).

## frame_sink

Defines the `FrameSink` trait that any frame consumer must implement, and `FakeFrameSink` as a no-op test double. The `Box<Self>` receiver on `finish` enforces single-call finalization without a separate `Drop` impl, and the `Send` bound allows the boxed trait object to cross thread boundaries into the encoder thread. Key items: `FrameSink` (trait with `push` and `finish`), `FakeFrameSink` (test double recording pushed frame dimensions).

## ffmpeg_encoder

Implements `FrameSink` by spawning a child `ffmpeg` process and writing raw BGRA bytes to its stdin. Hardware encoder selection (`h264_nvenc`, `h264_qsv`, `h264_amf`, `h264_mf`, then `libx264`) is probed once at startup and cached in a `OnceLock`. Key items: `FfmpegFrameSink` (active encode session wrapping the child process), `prewarm` (triggers the hardware probe and logs diagnostics), `FfmpegFrameSink::new` (real-time recording quality), `FfmpegFrameSink::new_hq` (higher quality settings with `f64` fps).

## vfr_segments

Pause-aware VFR recording sink for the legacy capture path: one MP4 part per unpaused span, concat-copied into `video.mp4` at `finish`, so a paused span never becomes a PTS gap the export would read as a frozen tail. Part 0 IS the output, so an unpaused recording writes one file and never remuxes. Key items: `VfrSegments` (the `FrameSink`, overriding `split`), `part_path` and `concat_list` (pure, unit-tested helpers).

## ffmpeg_args

The export's ffmpeg arguments, unit-tested without ffmpeg: `export_args(format, h264_encoder, size, fps, crf, pixels, out_path)` and `bitrate` (`ffmpeg_args.md`).

## pieces

`drop_broken_end`: cuts a video that was cut off back to its last whole piece. See `pieces.md`.
