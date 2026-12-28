# src-tauri/src/export/looks/ink/art/chart/lines/dots.rs

## NAMED

The most rows that are all named when the chart has no focus.

## ends

The low end, high end and step of an axis. Numbers near zero start at zero.

## dots

```rust
pub fn dots(pen: &mut Pen, s: &Sheet)
```

One dot for each row: the first number across, the second up, the third its area. Without a third number all dots are alike. `columns` name the two axes. `least` and `most` set the ends of the upward axis, and `grid` draws its lines. Large dots are drawn first and focused ones last. The names lie over all dots: inside of a dot with room for its own, else beside it.
