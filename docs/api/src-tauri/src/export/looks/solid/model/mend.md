# src-tauri/src/export/looks/solid/model/mend.rs

What files often leave out.

## with_normals

```rust
pub fn with_normals(points: &[P3], uv: &[[f32; 2]], faces: &[[u32; 3]]) -> (Mesh, Vec<u32>)
```

Normals for a body that came without: smooth over round places and sharp at edges. An edge needs corners of its own on both sides, so there is a list of the corner that each one comes from as well.

## is_closed

```rust
pub fn is_closed(points: &[P3], faces: &[[u32; 3]]) -> bool
```

Whether every edge has a face on both sides, so that the inside can never be seen.
