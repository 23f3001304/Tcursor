# src-tauri/src/export/looks/solid/draw/soft/gather.rs

## gathered

```rust
pub fn gathered(l: Level, back: bool) -> Level
```

Spreads every place of a layer over a round as wide as it is soft. With `back` the softer of two things lies behind the other and stays there. At most 56 places are looked at for a pixel, those further out in smaller copies.
