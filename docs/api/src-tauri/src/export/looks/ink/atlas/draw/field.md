# src-tauri/src/export/looks/ink/atlas/draw/field.rs

Turns an outline into distances.

## Field

```rust
pub struct Field {
    pub size: [usize; 2],
    pub data: Vec<u8>,
}
```

A picture of distances: 128 lies on the edge of the letter, more is inside.

## field

```rust
pub fn field(all: &[Edge], from: [f32; 2], size: [usize; 2], reach: f32) -> Field
```

Exact distances to the outline, up to `reach` texels away from it. Which texels are ink is found line by line with the winding rule; the distance of every texel comes from the nearest piece of `shell`.

## inside

```rust
pub fn inside(edges: &[Edge], [x0, y0]: [f32; 2], [w, h]: [usize; 2]) -> Vec<bool>
```

Which texels lie in the ink, line by line.
