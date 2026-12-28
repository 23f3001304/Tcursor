# src-tauri/src/export/looks/solid/draw/tile/light.rs

How much light the points of a tile see. That is the slow part, so it is worked out for every fourth pixel where a surface runs on, and for squares of two by two pixels elsewhere.

## STEP

```rust
pub const STEP: usize = 4;
```

The light is worked out for every fourth pixel and goes evenly between them on one surface.

## KNOTS

```rust
pub const KNOTS: usize = SIZE / STEP + 1;
```

How many such pixels a tile has in a row, with the first one of the next tile.

## Light

```rust
pub struct Light {
    points: Vec<Option<Point>>,
    knots: Vec<Knot>,
    tones: Vec<Option<[f32; 4]>>,
    near: Vec<[Knot; KEPT]>,
    dark: Vec<Option<f32>>,
}
```

How much of the lamps the points of a tile see.

## Light::begin

```rust
pub fn begin(&mut self, studio: &Studio, first: usize, at: impl Fn(usize, usize) -> Option<Point>)
```

`at` gives the point in the middle of a pixel, None where more than one thing is seen. Every `first`th knot is worked out, and what lies between knots that see the same gets its light from them.

## Light::four

```rust
pub fn four(&mut self, set: &Set, [x, y]: [usize; 2], faces: &[Id]) -> Option<[[f32; 4]; 4]>
```

The colours at the corners of a square of STEP pixels, when it shows one smooth piece of a thing. Between them the colour goes evenly, so its pixels need not be lit one by one.

## Light::colour

```rust
pub fn colour(&mut self, set: &Set, p: &Point, at: [usize; 2]) -> [f32; 4]
```

The colour of a point with its opacity.

## Light::shadow

```rust
pub fn shadow(&self, set: &Set, f: &Floor, at: [usize; 2], m: [f32; 2]) -> [f32; 4]
```

The shadow on the floor at a pixel around `m`. It is darkest right where something stands on it, so there it is worked out for each pixel.

## Light::floor

```rust
pub fn floor(&self, set: &Set, f: &Floor, [x, y]: [usize; 2], m: [f32; 2]) -> Option<[[f32; 4]; 4]>
```

The shadow at the corners of a square of STEP pixels that shows nothing but the floor.

## Floor

```rust
pub struct Floor {
    deep: P3,
    at: P3,
    up: P3,
    tone: [f32; 3],
    alpha: f32,
}
```

The floor under the scene, as the eye sees it.

## Floor::of

```rust
pub fn of(set: &Set) -> Option<Floor>
```

None when the scene has no floor or a see-through one.

## Floor::deep

```rust
pub fn deep(&self, m: [f32; 2]) -> f32
```

How deep it is at a spot of the picture.

## Floor::point

```rust
pub fn point(&self, set: &Set, m: [f32; 2]) -> Option<Point>
```

Where the eye meets the floor at a pixel. None above the horizon.
