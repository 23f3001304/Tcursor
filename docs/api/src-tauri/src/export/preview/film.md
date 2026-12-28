# src-tauri/src/export/preview/film.rs

The recording, one picture at a time, screen and webcam. A view that is asked for the same moments again and again can keep the last few.

## From

```rust
enum From { Screen, Camera }
```

Which film a kept picture came from.

## Film

```rust
pub(crate) struct Film { paths: ProjectPaths, room: usize, kept: Vec<((From, u32), Vec<u8>)>, camera: bool }
```

The project's films and the kept pictures. `room` is how many are kept.

## Film::of

```rust
pub fn of(paths: &ProjectPaths) -> Film
```

Keeps nothing until `keeping` is called.

## Film::keeping

```rust
pub fn keeping(self, room: usize) -> Film
```

Keeps the last `room` pictures, dropping the oldest.

## Film::without_camera

```rust
pub fn without_camera(self) -> Film
```

Never gives a webcam picture.

## Film::paths

```rust
pub fn paths(&self) -> &ProjectPaths
```

The project.

## Film::screen

```rust
pub fn screen(&mut self, meta: &RenderMeta, time_ms: u32, buf: &mut [u8]) -> Result<()>
```

The screen at `time_ms` of the recording, as nv12 in `meta.screen_crop` (`one_frame::screen_at`).

## Film::known

```rust
fn known(&self, at: (From, u32)) -> Option<&Vec<u8>>
```

A kept picture.

## Film::keep

```rust
fn keep(&mut self, at: (From, u32), px: &[u8])
```

Keeps a picture, if there is room for any.

## Film::webcam

```rust
pub fn webcam(&mut self, meta: &RenderMeta, time_ms: u32) -> Option<Vec<u8>>
```

The webcam picture at recording time `time_ms` (the file is read at `video_start + time_ms`), as nv12 at `meta.webcam_w` by `meta.webcam_h`. `None` without a webcam file or when it holds no frame. A decode error is logged and gives `None`, so a broken webcam file never costs the whole preview frame.

## Film::screens

```rust
pub fn screens(&mut self, meta: &RenderMeta, times: &[u32]) -> Result<Vec<Vec<u8>>>
```

Pictures that lie near each other, decoded in one go. A leap of more than `LEAP_MS` or back in time begins a new run.
