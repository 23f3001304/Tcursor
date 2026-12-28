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
    each: u32,
}
```

A see-through face over a pixel, as deep as the nearest of its spots. Of a moving one the depth at each spot is kept too (`Cover::at`).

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
