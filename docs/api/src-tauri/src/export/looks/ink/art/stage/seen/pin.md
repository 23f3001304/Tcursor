# src-tauri/src/export/looks/ink/art/stage/seen/pin.rs

Finds the spots of a stage on the sheet.

## Held

```rust
pub struct Held {
    pub cast: Cast,
    pub eye: Eye,
    pub root: Place,
    pub on: [f32; 4],
    pub at: Turn,
    pub rooms: OnceLock<Vec<[P3; 2]>>,
}
```

A stage as it was drawn.

## Held::spot

```rust
pub fn spot(&self, pin: &Pin, whole: &str, l: &Live) -> Option<([f32; 2], f32)>
```

Where the spot of a pin is, and how much of it can be seen. It is looked at from 24 places close together, so a label fades and does not jump when its spot goes behind something. A spot in the middle of a thing is not hidden by that thing, one that was said by `x`, `y`, `z` is hidden when the thing turns it away.
