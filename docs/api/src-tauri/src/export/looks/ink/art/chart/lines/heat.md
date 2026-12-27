# src-tauri/src/export/looks/ink/art/chart/lines/heat.rs

## heat

```rust
pub fn heat(pen: &mut Pen, s: &Sheet)
```

A field for every number: rows down, columns across, from the colour `card` towards `accent` as the number gets larger between `least` and `most`, which default to the smallest and largest of the table. Numbers are written where they fit, and column names are thinned out when they would touch.
