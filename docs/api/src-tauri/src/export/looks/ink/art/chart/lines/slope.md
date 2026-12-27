# src-tauri/src/export/looks/ink/art/chart/lines/slope.rs

## slope

```rust
pub fn slope(pen: &mut Pen, s: &Sheet)
```

One straight line for each row from its first to its last column, between two upright axes named by the first and last of `columns`. Name and number stand at both ends, moved apart where they would cover each other. The scale does not start at zero; `least` and `most` set its ends.
