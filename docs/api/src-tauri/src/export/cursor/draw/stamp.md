# src-tauri/src/export/cursor/draw/stamp.rs

The list of sprite copies to draw on one frame, and the rasterizer that draws them into a premultiplied layer.

## Clip

```rust
pub type Clip = (i32, i32, i32, i32);
```

`x0, y0, x1, y1` in output pixels.

## Stamp

```rust
pub struct Stamp { pub at: (f32, f32), pub scale: (f32, f32), pub angle_deg: f32, pub alpha: f32 }
```

One copy: where the hotspot goes, the scale on each axis, the rotation and the opacity.

## Print

```rust
struct Print { art: Arc<Art>, hot: (f32, f32), s: Stamp, clip: Clip }
```

A queued copy. Two are equal when they use the same art and the same numbers.

## Print::eq

```rust
fn eq(&self, o: &Self) -> bool
```

Compares art by pointer.

## Canvas

```rust
pub struct Canvas { pub w: u32, pub h: u32, prints: Vec<Print> }
```

What to stamp on one frame. Two equal canvases paint the same pixels, so a resting pointer is drawn and uploaded once.

## Canvas::new

```rust
pub fn new(w: u32, h: u32) -> Self
```

An empty canvas of the output size.

## Canvas::stamp

```rust
pub fn stamp(&mut self, spr: &CursorSprite, s: Stamp, clip: Clip)
```

Queues the sprite with its hotspot on `s.at`, at any fraction of a pixel. Invisible, empty or non-finite stamps are dropped.

## Canvas::paint

```rust
pub fn paint(&self, px: &mut [u8]) -> Option<[u32; 4]>
```

Draws every stamp in order, rows in parallel, and returns the box touched (`None` if nothing is on the frame). The form `Layer::paint` expects.

## Print::row

```rust
fn row(&self, line: &mut [u8], y: u32, (x0, x1): (u32, u32))
```

One row of one copy: maps each output pixel back into the sprite, samples it, and blends premultiplied "over", alpha included.

## Print::reach

```rust
fn reach(&self, w: u32, h: u32) -> Option<[u32; 4]>
```

The part of the frame the copy can touch: the rotated ink box, clamped to the frame and the clip.
