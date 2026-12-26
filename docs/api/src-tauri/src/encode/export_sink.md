# src-tauri/src/encode/export_sink.rs

The export's ffmpeg process: raw frames in on stdin, the video file out.

## ExportSink

```rust
pub struct ExportSink(Worker);
```

A running encoder. Dropping it without `finish` kills ffmpeg.

## ExportSink::new

```rust
pub fn new(out_path: &str, size: (u32, u32), fps: u64, settings: &ExportSettings, pixels: Pixels) -> Result<Self>
```

Picks the H.264 encoder for this size (`h264_encoder_for`, MP4 only), builds `export_args` and starts ffmpeg as "the encoder".

## ExportSink::push

```rust
pub fn push(&mut self, frame: &[u8]) -> Result<()>
```

Writes one frame. If the write fails, the error is ffmpeg's own last words rather than the broken pipe.

## ExportSink::finish

```rust
pub fn finish(mut self) -> Result<()>
```

Closes stdin and waits for ffmpeg to succeed.
