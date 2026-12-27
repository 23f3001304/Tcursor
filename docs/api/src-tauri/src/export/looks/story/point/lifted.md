# src-tauri/src/export/looks/story/point/lifted.rs

Pointing looks that take the box off the window.

## hologram

```rust
pub fn hologram(n: &Now) -> State
```

Floats a copy of the box above it. It replaces the clicks with two points, which the shader uses as the two ends of the beam.

## sticker

```rust
pub fn sticker(n: &Now) -> State
```

Peels the box off with a curled corner and holds it toward the middle. The pointer fades out meanwhile.
