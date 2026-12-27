# src-tauri/src/export/looks/solid/draw/tile/cover.rs

Which face is the nearest one at every spot of a tile.

## SPOTS

```rust
pub const SPOTS: usize = 16;
```

How many spots of a pixel are looked at. 16 give an edge that turns slowly without steps.

## Mask

```rust
pub type Mask = u16;
```

One bit for each spot.

## NONE

```rust
pub const NONE: u32 = u32::MAX;
```

The number that stands for no face.

## AT

```rust
pub const AT: [[f32; 2]; SPOTS] = ..;
```

Where in a pixel is looked at, from its middle: no two of them in one row or column.

## Layer

```rust
pub struct Layer {
    pub pixel: u32,
    pub mask: Mask,
    pub face: u32,
    pub deep: f32,
}
```

A see-through face over a pixel.

## Cover

```rust
pub struct Cover {
    pub ids: Vec<[u32; SPOTS]>,
    near: Vec<[f32; SPOTS]>,
    layers: Vec<Layer>,
}
```

Which face is seen at every spot of a tile.

## Cover::clear

```rust
pub fn clear(&mut self)
```

Empties it for the next tile. Its memory is used again.

## Cover::lay

```rust
pub fn lay(&mut self, f: &Face, id: u32, from: [usize; 2], clear: bool)
```

Lays one face over the tile that starts at pixel `from`. A `clear` one hides nothing and becomes a layer. Round faces are a little nearer in their middle than the flat triangle, so that two round bodies meet in a smooth line.

## Cover::order

```rust
pub fn order(&mut self)
```

To be called once after every face of the tile is laid, before `through`. Layers behind something solid that was laid later are taken out here, and the rest goes from far to near.

## Cover::through

```rust
pub fn through(&self, pixel: usize) -> &[Layer]
```

The see-through layers over a pixel, the furthest one first.
