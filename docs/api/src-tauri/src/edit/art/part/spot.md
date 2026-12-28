# src-tauri/src/edit/art/part/spot.rs

A point of a line.

## Spot

```rust
pub struct Spot(pub [f32; 3]);
```

x and y, and z when the line goes through space. Written as two numbers when z is 0, so that flat drawings look as before.
