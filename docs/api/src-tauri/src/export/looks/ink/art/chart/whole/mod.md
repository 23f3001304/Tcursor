# src-tauri/src/export/looks/ink/art/chart/whole/mod.rs

Charts of parts of a whole, and the list of names that goes with them.

## count

Waffle and people. See `count.md`.

## donut

Donut and gauge. See `donut.md`.

## strip

See `strip.md`.

## shares

```rust
pub fn shares(s: &Sheet) -> Vec<f32>
```

Each row's share of the whole, 0 to 1. Numbers below zero count as 0. The whole is the sum, or `most` when that is larger, and then the rest of the chart stays empty.

## list

```rust
pub fn list(pen: &mut Pen, s: &Sheet, [x, y, w, h]: [f32; 4])
```

Names with their colours and numbers, one under the other, centred in the box.

## list_wide

How wide the list wants to be.

## halves

```rust
pub fn halves(s: &Sheet) -> ([f32; 4], Option<[f32; 4]>)
```

A square for the picture and a box for the list: side by side when the chart is wider than 1.15 times its height, else one over the other. Without names there is only the square.
