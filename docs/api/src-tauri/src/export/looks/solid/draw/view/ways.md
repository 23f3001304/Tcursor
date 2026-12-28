# src-tauri/src/export/looks/solid/draw/view/ways.rs

What moves while the picture is shown.

## ways

```rust
pub fn ways(t: &Thing, v: &View, then: &View, now: &[Corner]) -> Vec<Way>
```

The way of each corner of a thing. Nothing when no corner moves by more than 0.3 pixels.

## along

```rust
pub fn along(f: &mut Face, ways: &[Way])
```

Makes the room and the depths of a face as large as its whole way.
