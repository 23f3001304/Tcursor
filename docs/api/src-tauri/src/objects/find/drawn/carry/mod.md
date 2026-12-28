# src-tauri/src/objects/find/drawn/carry/mod.rs

The shape in a picture that the model has not looked at, from the shapes before and after it.

## Picture

```rust
pub struct Picture<'a> { pub rgb: &'a [u8], pub size: (usize, usize) }
```

A picture in colour.

## Known

```rust
pub struct Known<'a> { pub pic: Picture<'a>, pub mask: &'a Mask }
```

A picture the model has looked at, with its mask.

## lies

```rust
fn lies(m: &Mask, size: (usize, usize)) -> Option<(Spot, f32)>
```

The middle of a mask and how large it is, in points.

## moved

```rust
fn moved(from: Picture, mask: &Mask, to: Picture, guess: Move) -> Move
```

How the thing has moved from one picture to another. First as a whole, then tile by tile, and tiles that went another way are left out.

## warped

```rust
fn warped(mask: &Mask, size: (usize, usize), m: &Move) -> Option<Vec<f32>>
```

The mask after a move.

## apart

```rust
fn apart(a: &[f32], b: &[f32], w: usize) -> f32
```

How far apart the edges of two masks are, as a mean, in fields.

## between

```rust
pub fn between(a: Known, b: Known, to: Picture, part: f32) -> Option<(Mask, f32)>
```

The mask for a picture between two others, `part` of the way from the first to the second, and how far apart the two sides are in points.
