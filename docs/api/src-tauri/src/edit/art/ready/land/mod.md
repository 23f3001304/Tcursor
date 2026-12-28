# src-tauri/src/edit/art/ready/land/mod.rs

Where there is land on the Earth, for maps and globes made of dots. The coasts were drawn by hand for this project, one bit for every field of one degree; they are right for dots and too coarse for outlines.

## LAND

```rust
const LAND: &[u8; 8100]
```

360 fields across and 180 down, from the north and from 180 degrees west.

## land

```rust
pub fn land(east: f32, north: f32) -> bool
```

Whether a place is on land. Degrees to the east go around, so 190 is the same as -170. Large lakes and inland seas are water.
