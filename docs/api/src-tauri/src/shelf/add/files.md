# src-tauri/src/shelf/add/files.rs

Turns picture and video files into the PNG files of an asset, with ffmpeg.

## LARGE

The longer side of a picture, at most.

## LARGE_MOVING

The longer side of a moving picture, at most.

## MOST_SECS

The most seconds of a moving picture that are kept.

## MOST_FPS

The most frames a second.

## drawn

One run of ffmpeg into PNG, with alpha. True when it succeeded.

## no_larger

The filter that shrinks to a side length and never enlarges.

## png_size

The size of a PNG from its head.

## thumb

The 320 pixel picture of an asset.

## rate

The frame rate of a file from ffprobe, 24 when it gives none, at most `MOST_FPS`.

## still

```rust
pub fn still(dir: &Path, src: &Path, a: &mut Asset) -> Result<(), String>
```

One picture. An animated file of these endings gives its first frame.

## moving

```rust
pub fn moving(dir: &Path, src: &Path, ext: &str, a: &mut Asset) -> Result<(), String>
```

The frames of a moving picture. A WebM is read with `libvpx-vp9` first, the decoder that keeps its transparency. A file with a single frame becomes a picture.
