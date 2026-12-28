# src-tauri/src/export/looks/ink/pen/drawn.rs

Drawing free shapes with the pen.

## FINE

```rust
const FINE: f32 = 4.0;
```

How many ems a filled shape is kept at, fine enough for its corners.

## WIDE

```rust
const WIDE: f32 = 1.0;
```

The same for soft edges and lines around it, coarser so that there is room for a wide edge.

## Pen::shape

```rust
pub fn shape(&mut self, lines: &[Vec<P2>], e: Edge, p: impl Into<Paint>)
```

Fills an outline of several lines. A hole goes around the other way. Lines of fewer than three points are left out. An `Edge` that is soft or further out draws its shadow or its light.
