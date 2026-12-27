# src-tauri/src/export/looks/solid/shapes/pull/line/joined.rs

Outlines that lie on each other or cross themselves as one clean outline. Letters of many fonts are drawn from several strokes that overlap.

## joined

```rust
pub fn joined(loops: &[Vec<P2>], size: f32) -> Option<Vec<Vec<P2>>>
```

The outline around everything that the given ones cover together, with the ink on its left. A place that they go around the wrong way is empty. None when no outline touches another one: then they are fine as they are.
