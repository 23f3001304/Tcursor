# src-tauri/src/objects/find/glimpse.rs

One picture with an object in it, for somebody who points at it.

## Glimpse

```rust
pub struct Glimpse { pub object: Object, pub size: (u32, u32), pub rgb: Vec<u8>, pub shape: Vec<u8> }
```

The picture, the shape, and the object with what was read off the picture.

## How

```rust
pub struct How { pub plain: bool, pub corners: bool }
```

Whether the models are missing, and whether the sides of a box shall be made exact.

## read_off

```rust
fn read_off(o: &mut Object, how: How, s: Sight) -> Result<()>
```

Finds the card under a point when there are no models, and the exact sides and round corners of a box.

## glimpse

```rust
pub fn glimpse(paths: &ProjectPaths, o: &Object, how: How, w: &Watch, eyes: impl FnOnce(Ask) -> Result<Box<dyn Eyes>, String>) -> Result<Glimpse, String>
```

Looks at the one picture of the object's moment.

## boxed

```rust
fn boxed([x, y, bw, bh]: [f32; 4], round: f32, (w, h): (usize, usize)) -> Vec<u8>
```

A box with round corners as a shape.

## Glimpse::seen

```rust
pub fn seen(&self) -> bool
```

Whether there is more of it than a few stray points.

## Glimpse::lit

```rust
pub fn lit(&self) -> Option<String>
```

Only the shape, white on nothing, as the address of a picture.
