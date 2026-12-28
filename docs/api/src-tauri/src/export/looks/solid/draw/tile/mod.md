# src-tauri/src/export/looks/solid/draw/tile/mod.rs

One tile of the picture. First it finds out which face is seen at each of 16 spots of every pixel, then it works out the colour once for each surface in a pixel.

## SIZE

```rust
pub const SIZE: usize = 32;
```

Pixels along one side of a tile.

## Tile

```rust
pub struct Tile {
    cover: Cover,
    light: Light,
    shine: Vec<P3>,
}
```

The lists that a tile needs. One is used for many tiles after each other.

## Fill

```rust
pub struct Fill {
    pub deep: f32,
    pub spots: Mask,
}
```

What a slice of the scene shows in one pixel: how deep that is, and at which of its 16 spots something is seen. Where something moves by, the depth is the mean of all that it shows.

## Drawn

```rust
pub struct Drawn {
    pub pixels: Vec<[u8; 4]>,
    pub shine: Vec<P3>,
    pub fills: Vec<Fill>,
}
```

The pixels of a tile, and the light that it throws around for each cell of the halo. Either is empty when there is nothing. `fills` is there for each pixel when only a slice of the scene is drawn.

## Tile::drawn

```rust
pub fn drawn(&mut self, set: &Set, list: &[Id], at: [usize; 2], slice: Slice) -> Drawn
```

Draws the tile `at` with the faces of `list`.

Only what lies in the `slice`. The floor is behind everything and only in the furthest one.
