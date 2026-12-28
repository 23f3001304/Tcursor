# src-tauri/src/export/looks/solid/draw/tile/pixel.rs

The colour of a pixel in which more than one smooth surface is seen.

## Tile::pixel

```rust
pub fn pixel(&mut self, set: &Set, list: &[Id], floor: Option<&Floor>, at: [usize; 2], m: [f32; 2]) -> [f32; 4]
```

The colour of one pixel, with everything that is seen in it. Each of its 16 spots puts what lies there over each other, the furthest first, and the mean of them is the pixel. `at` is where it lies in the tile, `m` its middle on the picture.
