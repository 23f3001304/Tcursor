# src-tauri/src/export/looks/ink/business/number/chart.rs

The small pictures above the number.

## ease

```rust
pub fn ease(t: f32, from: f32, long: f32) -> f32
```

Fast at first, then slower and slower.

## chart

```rust
pub fn chart(pen: &mut Pen, kind: usize, [x, y, w, h]: [f32; 4], t: f32, share: f32, c: Rgb)
```

Bars, a line or a ring that grow while the number counts. `share` is how full the ring gets.

## line

```rust
fn line(pen: &mut Pen, [x, y, w, h]: [f32; 4], run: f32, c: Rgb)
```

The line with its end point and the light area below it.
