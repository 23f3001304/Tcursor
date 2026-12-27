# src-tauri/src/export/looks/solid/shapes/cube.rs

The box with round edges.

## cube

```rust
pub fn cube(size: P3, round: f32) -> Arc<Mesh>
```

A box around the middle with edges as round as asked for, at most half of its shortest side.
