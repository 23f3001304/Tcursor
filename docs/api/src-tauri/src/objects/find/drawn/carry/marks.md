# src-tauri/src/objects/find/drawn/carry/marks.rs

Points of a thing that are easy to find again.

## Mark

```rust
pub struct Mark { x: f32, y: f32, tone: [i32; 3] }
```

A place and its colour.

## Picture::at

```rust
fn at(&self, x: i32, y: i32) -> [i32; 3]
```

The colour of a point. Outside of the picture it is that of its border.

## Picture::clear

```rust
fn clear(&self, x: i32, y: i32) -> i32
```

How much the picture changes there.

## off

```rust
pub fn off(marks: &[Mark], to: Picture, m: &Move) -> i32
```

How badly the marks fit after a move. One mark counts only so much, so what stands in front of a thing does not push it away.

## searched

```rust
pub fn searched(marks: &[Mark], to: Picture, m: Move, far: i32) -> (i32, Move)
```

The best place around the one `m` says, first in large steps, then in small ones.

## marks

```rust
pub fn marks(from: Picture, mask: &Mask) -> Vec<(Spot, Vec<Mark>)>
```

The clearest points of a thing, tile by tile, each with the middle of its tile.
