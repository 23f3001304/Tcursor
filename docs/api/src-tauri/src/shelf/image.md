# src-tauri/src/shelf/image.rs

The pixels of pictures, read once and kept while they are in use, and their soft shadows.

## Image

```rust
pub struct Image { pub size: [usize; 2], pub data: Vec<u8> }
```

RGBA, with the opacity already multiplied into the colours.

## Key

The id, the number of the frame, and whether it is the shadow.

## Kept

Pictures in use with their size in bytes, the last used at the end.

## MOST

```rust
const MOST: usize = 256 << 20;
```

The most bytes kept. The least recently used go first.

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
