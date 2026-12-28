# src-tauri/src/encode/ffmpeg_args.rs

The ffmpeg arguments of one export encode, built without starting a process so they can be unit-tested.

## GIF_COLOURS

```rust
const GIF_COLOURS: &str;
```

The GIF filter graph: a palette per picture. One palette for the whole video would hold every picture in memory until the last one, about a quarter of a gigabyte a second at 1080p.

## BT709

```rust
const BT709: [&str; 8];
```

The BT.709 limited-range colour tags.

## ss

```rust
fn ss(items: &[&str]) -> Vec<String>
```

Owned copies of string slices.

## bitrate

```rust
pub fn bitrate((w, h): (u32, u32), fps: u64, crf: u8) -> u64
```

Bits a second for encoders that take no quality number: 12M at 1080p60 and quality 24, growing with pixel rate to the power 0.8, doubling every 6 quality steps, clamped to 1M..240M.

## h264_args

```rust
pub(crate) fn h264_args(encoder: &str, size: (u32, u32), fps: u64, crf: u8) -> Vec<String>
```

Quality arguments per H.264 encoder. `libx264` uses `-crf`; `h264_nvenc` constant quality with adaptive quantisation, lookahead and 2 B-frames; `h264_qsv`, `h264_amf` and any other use `bitrate` with a 1.5x maximum and 2x buffer.

## export_args

```rust
pub fn export_args(format: Format, h264_encoder: &str, (width, height): (u32, u32), fps: u64, crf: u8, pixels: Pixels, out_path: &str) -> Vec<String>
```

Everything after the program name: raw frames on stdin, then the format's encode flags, then `out_path`.

### Inputs

- `format` - MP4, WebM or GIF.
- `h264_encoder` - the probed encoder name; used for MP4 only.
- `(width, height)`, `fps` - the frames' size and rate.
- `crf` - the quality slider. GIF ignores it.
- `pixels` - the layout of the frames written to stdin. NV12 is tagged BT.709 on both sides of the encoder.
- `out_path` - the output file.

### Implementation

- MP4: the H.264 encoder with a keyframe every 2 s; `yuv420p` for libx264, `nv12` for hardware.
- WebM: `libvpx-vp9` constant quality, `-row-mt 1 -tile-columns 2` to use every core.
- GIF: `GIF_COLOURS`, looping.

Tests are in `ffmpeg_args_tests.rs`.

### Used by

- `src-tauri/src/encode/export_sink.rs` - `ExportSink::new`.
