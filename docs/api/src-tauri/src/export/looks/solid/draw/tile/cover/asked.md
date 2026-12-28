# src-tauri/src/export/looks/solid/draw/tile/cover/asked.rs

What a tile wants to know when all its faces are laid.

## Cover::nearest

```rust
pub fn nearest(&self, pixel: usize) -> Option<f32>
```

How deep the nearest solid thing in a pixel is. None when there is none.

## Cover::order

```rust
pub fn order(&mut self)
```

To be called once after every face of the tile is laid, before `through`. The layers go from far to near.

## Cover::one

```rust
pub fn one(&self, pixel: usize) -> Option<u32>
```

The one face over a whole pixel, NONE when nothing is there. No answer when there are several.

## Cover::ids

```rust
pub fn ids(&self, pixel: usize) -> [u32; SPOTS]
```

The face at each spot of a pixel.

## Cover::at

```rust
pub fn at(&self, l: &Layer, spot: usize) -> f32
```

How deep a layer is at one of its spots. The spots of something that moves are looked at at other times, so which of two layers is nearer can be told for one spot, but not for the whole pixel.

## Cover::seen_through

```rust
pub fn seen_through(&self) -> bool
```

Whether any see-through face lies on the tile.

## Cover::through

```rust
pub fn through(&self, pixel: usize) -> &[Layer]
```

The see-through layers over a pixel, the furthest one first.
