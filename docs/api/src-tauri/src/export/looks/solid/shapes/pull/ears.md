# src-tauri/src/export/looks/solid/shapes/pull/ears.rs

Flat outlines with holes as triangles.

## filled

```rust
pub fn filled(loops: &[Vec<P2>]) -> (Vec<P2>, Vec<[u32; 3]>)
```

The first outline without the others in it, as faces. The outline goes against the clock, the holes with it.
