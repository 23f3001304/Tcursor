# src-tauri/src/objects/find/surface.rs

Finds the sides of a card or a button in a picture of the screen.

## Sight

```rust
pub struct Sight<'a> { pub px: &'a [u8], pub w: i32, pub h: i32 }
```

A picture of the screen.

## apart

```rust
fn apart(a: [i32; 3], b: [i32; 3]) -> i32
```

How different two colours are.

## Sight::at

```rust
fn at(&self, x: i32, y: i32) -> [i32; 3]
```

The colour of a point.

## Sight::frame

```rust
fn frame(&self) -> Frame
```

The picture as the reader of screens takes it.

## Sight::line

```rust
fn line(&self, was: i32, (from, to): (i32, i32), upright: bool) -> i32
```

The line near a side across which the picture changes most.

## Sight::sides

```rust
fn sides(&self, [x, y, w, h]: [f32; 4]) -> [i32; 4]
```

The sides of a box in points.

## Sight::under

```rust
pub fn under(&self, [x, y]: [f32; 2]) -> Option<[f32; 4]>
```

The card, the button or the picture at a place.

## Sight::exact

```rust
pub fn exact(&self, rect: [f32; 4]) -> [f32; 4]
```

The same box with its sides where the picture has them, when they are only a few points away.

## Sight::corners

```rust
pub fn corners(&self, rect: [f32; 4]) -> f32
```

How round the corners are, from where each of the first rows begins.
