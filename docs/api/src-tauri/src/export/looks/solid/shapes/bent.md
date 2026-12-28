# src-tauri/src/export/looks/solid/shapes/bent.rs

## bent

```rust
pub fn bent(size: P3, corner: f32, curl: f32) -> Arc<Mesh>
```

A card with round corners, bent around its upright axis by `curl` degrees, with its picture on the inner side. Below zero the picture is outside.
