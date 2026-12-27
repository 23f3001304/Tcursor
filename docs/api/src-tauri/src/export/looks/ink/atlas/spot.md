# src-tauri/src/export/looks/ink/atlas/spot.rs

Finds the best place to fly through a letter.

## widest

```rust
pub fn widest(g: &Glyph) -> Option<[f32; 3]>
```

The middle and the radius of the largest circle that fits into the ink of a letter, in ems from the start of its baseline. `None` for a letter without ink. Kept after the first call.
