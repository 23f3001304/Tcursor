# src-tauri/src/export/looks/ink/art/cam/way.rs

What the camera over a sheet sees, and the ways between two such views.

## EYE

```rust
const EYE: f32 = 1900.0;
```

How far the eye is from the page, in its units.

## RISE

```rust
const RISE: f64 = 1.35;
```

How high a flight rises for its distance.

## FAR

```rust
const FAR: f32 = 1.6;
```

From how many picture widths on `Way::Auto` flies in an arc.

## NEAR

```rust
const NEAR: f32 = 0.08;
```

Nearer to the eye than this share of its distance nothing is drawn.

## Shot

```rust
pub struct Shot { pub mid: [f32; 2], pub wide: f32, pub turn: f32, pub tip: f32, pub flip: f32 }
```

The point of the sheet in the middle of the picture, how wide a piece of the sheet is seen, and how it leans.

## Shot::on

```rust
pub fn on(&self, page: f32, z: f32) -> Option<(Turn, f32)>
```

How something `z` units above the sheet lies on a page of this width, and how near it is to the eye: 1 on the sheet, 0 at the eye. `None` when it is beside or behind the camera.

## straight

```rust
fn straight(a: &Shot, b: &Shot, p: f32) -> ([f32; 2], f32)
```

The middle and the width at `p` of a straight way.

## arc

```rust
fn arc(a: &Shot, b: &Shot, p: f32) -> ([f32; 2], f32)
```

The same for the smoothest flight (van Wijk and Nuij, Smooth and efficient zooming and panning).

## between

```rust
pub fn between(a: &Shot, b: &Shot, way: Way, p: f32) -> Shot
```

The shot at `p` of a way, 0 to 1.
