# src-tauri/src/export/looks/solid/shapes/walled.rs

## walled

```rust
pub fn walled(outer: &Arc<Mesh>, inner: &Arc<Mesh>, place: Place) -> Arc<Mesh>
```

The outer body with the inner one left out of it: from outside nothing changes, but a cut shows a wall.
