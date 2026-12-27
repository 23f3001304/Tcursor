# src-tauri/src/export/looks/solid/shapes/round/along.rs

Tubes along a curve in space.

## through

```rust
pub fn through(points: &[P3], closed: bool) -> Vec<P3>
```

A smooth curve through the points, evenly fine. It does not swing out between points far apart.

## tube_along

```rust
pub fn tube_along(points: &[P3], thick: [f32; 2], closed: bool) -> Arc<Mesh>
```

A round tube along a curve through the points, for cables, arrows and arms. `thick` is its radius at the start and at the end. Open ends are round, a closed one comes back to its start.

### Behaviors

- `a_tube_along_a_line_keeps_its_thickness`
- `three_points_make_an_arc`

## pipe

```rust
pub fn pipe(points: &[P3], radius: f32, closed: bool) -> Arc<Mesh>
```

The same along straight pieces, for lines that are fine enough already.

## along

The mesh of both, smoothed through the points or not.
