# src-tauri/src/export/looks/solid/draw/halo.rs

What goes over the finished picture or lies between its pixels: the halo of shining things, the soft border and the rounding to 8 bit.

## CELL

```rust
pub const CELL: usize = 8;
```

The halo is worked out in squares of this many pixels.

## Halo

```rust
pub struct Halo {
    size: [usize; 2],
    light: Vec<[f32; 3]>,
}
```

The light that shining things throw around them, in cells of the picture.

## Halo::new

```rust
pub fn new(w: usize, h: usize) -> Halo
```

An empty halo for a picture of `w` by `h` pixels.

## Halo::put

```rust
pub fn put(&mut self, cells: &[[f32; 3]], wide: usize, at: [usize; 2])
```

Takes the light of a tile, whose first cell is `at`.

## Halo::over

```rust
pub fn over(&self, out: &mut [u8], w: usize, window: Window)
```

Lays the halo over the picture. Towards the border it goes out, so that it is never cut off.

## grain

```rust
pub fn grain(x: usize, y: usize) -> f32
```

Slow changes would show steps in 8 bit, so each pixel rounds in its own way, always the same.

## border

```rust
pub fn border(at: [usize; 2], size: [usize; 2]) -> f32
```

1 inside the picture, down to 0 at its border.
