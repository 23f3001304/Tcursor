# src-tauri/src/shelf/image.rs

The pixels of pictures, read once and kept while they are in use, and their soft shadows.

## Image

```rust
pub struct Image { pub size: [usize; 2], pub data: Vec<u8> }
```

RGBA, with the opacity already multiplied into the colours.

## Key

The id, the number of the frame, and what of it: `OWN`, its `SHADOW`, or how many times smaller, with `FRAMED` for one with clear texels around it.

## Kept

Pictures in use with their size in bytes, the last used at the end.

## OWN

## SHADOW

## MOST

```rust
const MOST: usize = 256 << 20;
```

The most bytes kept. The least recently used go first.

## decoder

```rust
fn decoder(bytes: Vec<u8>) -> zune_jpeg::JpegDecoder<Cursor<Vec<u8>>>
```

Reads a JPEG as RGBA.

## from_jpeg

```rust
pub(super) fn from_jpeg(bytes: &[u8]) -> Option<Image>
```

A picture out of the bytes of a JPEG.

## bundled

```rust
pub(super) fn bundled(p: &Photo) -> Option<Image>
```

One that comes with TCursor. A thing without its ground gets its opacity from the second picture on the right of its file.

## jpeg

A reader for a JPEG that gives RGBA.

## is_full

Whether a file is a frame without see-through parts (`FULL`).

## size

```rust
pub(super) fn size(file: &Path) -> Option<[usize; 2]>
```

How large a picture is, from its head.

## read

```rust
pub(super) fn read(file: &Path) -> Option<Image>
```

A PNG of any colour type, or a JPEG, as `Image`.

## kept

A picture from the cache, or made now.

## frame

The file of one frame: `.jpg` when it is there, else `.png`.

## image

```rust
pub fn image(id: &str, at: f32) -> Option<(u32, Arc<Image>)>
```

A picture, or the frame of a moving picture `at` seconds after it began, with the number of the frame. A moving picture begins again at its end. A model gives its portrait. `None` for a drawing and for an asset that is gone.

## ROOM

```rust
pub const ROOM: usize = 5;
```

The clear texels around a smaller picture that is not cut off, so that its edges can run out.

## COARSEST

The most times a picture is made smaller.

## FRAMED

The mark in `Key` of a smaller picture with clear texels around it.

## coarse

```rust
pub fn coarse(r: f32) -> u32
```

How many times smaller a picture may be when it is out of focus by `r` of its own pixels: 1, 2, 4 and so on. The shader takes 40 points in a circle. A texel must be at most as wide as the gap between two of them, or the points can be seen as steps.

## less

```rust
fn less(of: &Image, by: usize, room: usize) -> Image
```

The mean of every `by` times `by` pixels, with `room` clear texels on every side.

## smaller

```rust
pub fn smaller(id: &str, nth: u32, of: &Image, by: u32, framed: bool) -> Option<Arc<Image>>
```

A picture so many times smaller, from the cache or made now. `framed` leaves clear texels around it.

## SMALL

The longer side of a shadow, without its margin.

## BEYOND

```rust
pub const BEYOND: f32 = 0.2;
```

How far a shadow reaches beyond its picture, in parts of its longer side.

## soften

A box blur of one line, three times over.

## dark

A small, blurred, dark copy of a picture's opacity.

## shadow

```rust
pub fn shadow(id: &str, nth: u32, of: &Image) -> Option<Arc<Image>>
```

The shadow of one frame, which follows the outline of what is seen.
