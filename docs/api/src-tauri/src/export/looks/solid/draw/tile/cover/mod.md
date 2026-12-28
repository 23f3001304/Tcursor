# src-tauri/src/export/looks/solid/draw/tile/cover/mod.rs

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
    one: Vec<u32>,
    ends: Vec<[f32; 2]>,
    spots: Vec<Spots>,
    layers: Vec<Layer>,
    slice: Slice,
}
```

Which face is seen at every spot of a tile.

## Cover::clear

```rust
pub fn clear(&mut self, slice: Slice)
```

Empties it for the next tile. Its memory is used again.

## Cover::lay

```rust
pub fn lay<'a>(
    &mut self,
    f: &Face,
    id: u32,
    from: [usize; 2],
    face: impl Fn(u32) -> &'a Face,
    first: impl Fn(u32, u32) -> bool,
)
```

Lays a solid face over the tile that starts at pixel `from`. Of two at one depth the `first` one is seen, and `face` gives the ones that lie here already. A pixel that one face covers as a whole is kept as one number, and what lies behind it is left out early. Round faces are a little nearer in their middle than the flat triangle, so that two round bodies meet in a smooth line.

## Cover::over

```rust
pub fn over<'a>(&mut self, f: &Face, id: u32, from: [usize; 2], face: impl Fn(u32) -> &'a Face)
```

Lays a see-through face, which hides nothing. To be called only after every solid one.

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
