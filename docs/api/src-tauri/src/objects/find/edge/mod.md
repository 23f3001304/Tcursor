# src-tauri/src/objects/find/edge/mod.rs

Brings a coarse mask to the edges of the picture it was made from. This is what decides whether a cut-out looks clean.

## Mask

```rust
pub struct Mask { pub w: usize, pub h: usize, pub px: Vec<u8> }
```

What a model answers: how much of the object there is, on a sheet that covers the whole picture.

## Mask::at

```rust
fn at(&self, x: f32, y: f32) -> f32
```

The mask between its points.

## Mask::room

```rust
fn room(&self, (w, h): (usize, usize), around: usize) -> Option<Room>
```

The part of the picture that has to be worked on.

## sides

```rust
fn sides(v: &[f32], inside: f32, outside: f32) -> Vec<Side>
```

Which points are surely inside, surely outside, or open.

## whole

```rust
pub fn whole(rgb: &[u8], size: (usize, usize), mask: &Mask) -> Vec<u8>
```

The shape at the size of the picture. A mask that is almost as fine already only gets its size.

## refined

```rust
fn refined(rgb: &[u8], (w, h): (usize, usize), mask: &Mask) -> Vec<u8>
```

Works out every point near the edge again from its colour and the colours on both sides, and then smooths along the edges of the picture. The colours of the thing are taken from close to its edge, so that a narrow dark rim counts as a part of it.
