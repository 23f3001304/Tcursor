# src-tauri/src/export/looks/solid/ray.rs

Looks along a line through the scene.

## hits

```rust
pub fn hits(t: &Thing, room: &[P3; 2], a: P3, b: P3) -> usize
```

How many faces of a thing lie between two points. `room` is the box of its mesh, by which most things are left out early.
