# src-tauri/src/export/pipeline/one_frame.rs

Decodes a single picture of a video, without the decode threads of a full run. The paused preview and the looks' stills use it.

## LOOK_BACK_MS

```rust
const LOOK_BACK_MS: [u64; 2] = [200, 2_000];
```

How far before the end of a film to look for its last picture: a little first, then more.

## frame_or_last

```rust
pub fn frame_or_last(film: &Path, at_ms: u64, buf: &mut [u8], open: impl Fn(u64) -> Result<RawDecoder>) -> Result<bool>
```

Reads the frame at `at_ms`, or the last frame before it when the film has none there. A film often ends a little before the recording does, and the export holds the last frame then. `false` when there is no frame at all. `open` starts a decoder at a given ms.

## RUN_UP_MS

```rust
const RUN_UP_MS: u64 = 500;
```

How long before the wanted moment decoding starts. A seek begins with the first picture after it, so it has to begin where an older one is sure to come up.

## screen_at

```rust
pub fn screen_at(video: &Path, crop: Option<(u32, u32)>, time_ms: u32, buf: &mut [u8]) -> Result<()>
```

The picture of the recording at `time_ms`, as nv12. It is found on the export's own 60 per second grid, so it is the same picture the export shows, also where two pictures of the recording meet. Past the end it gives the last frame.

## screens_at

```rust
pub fn screens_at(video: &Path, crop: Option<(u32, u32)>, times: &[u32], bytes: usize) -> Result<Vec<Vec<u8>>>
```

Several pictures of the recording from one run of the decoder, for times that grow and lie near each other. Behind the end the last picture stays.
