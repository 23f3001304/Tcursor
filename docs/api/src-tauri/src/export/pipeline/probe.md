# src-tauri/src/export/pipeline/probe.rs

Asks ffprobe for a video's size and which colour matrix its YUV uses.

## VideoInfo

```rust
pub struct VideoInfo { pub w: u32, pub h: u32, pub matrix: Matrix }
```

Size and matrix of the first video stream.

## probe_video

```rust
pub fn probe_video(video: &Path) -> Result<VideoInfo>
```

Reads width, height, codec, colour space and the encoder tag. Errors when there is no video stream.

## read_info

```rust
fn read_info(text: &str) -> Option<VideoInfo>
```

Parses ffprobe's `key=value` lines and picks the matrix with `color::matrix_of`.
