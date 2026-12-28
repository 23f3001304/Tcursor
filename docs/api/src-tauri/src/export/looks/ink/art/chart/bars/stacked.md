# src-tauri/src/export/looks/ink/art/chart/bars/stacked.rs

## stacked

```rust
pub fn stacked(pen: &mut Pen, s: &Sheet)
```

One bar for each row, made of a part for each column, with the sum at its end. Numbers below zero are left out. A part's number is written inside when it fits.

## over

```rust
fn over(pen: &mut Pen, s: &Sheet, starts: &[f32], y: f32, end: f32)
```

The names of the parts over the first bar, each where its part begins, with a short line in its colour. A long name moves the next one on, and none goes beyond `end`.
