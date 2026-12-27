# src-tauri/src/export/looks/solid/shapes/round/spin.rs

How a line turned around an axis becomes faces.

## Knot

```rust
pub struct Knot {
    pub at: P2,
    pub way: P2,
}
```

A point of the line that is turned around the axis, and the way its surface looks. Two knots at one place that look in different ways are a sharp edge.

## spin

```rust
pub fn spin(line: &[Knot], around: usize, closed: bool) -> Mesh
```

The body that a line makes when it goes around the upright axis. `closed` lines come back to their start.

### Behaviors

- `a_shape_has_no_hole_and_looks_to_the_outside`
- `a_shape_has_the_size_that_was_asked_for`

## rounded

```rust
pub fn rounded(line: &[P2], round: f32, closed: bool) -> Vec<Knot>
```

Straight pieces with their corners made round. The two ends of an open line stay as they are.

## curved

```rust
pub fn curved(line: &[P2]) -> Vec<Knot>
```

A curve through the points.
