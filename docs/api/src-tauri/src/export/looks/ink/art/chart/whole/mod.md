# src-tauri/src/export/looks/ink/art/chart/whole/mod.rs

Charts of parts of a whole.

## count

Waffle and people. See `count.md`.

## donut

Donut and gauge. See `donut.md`.

## labels

The name and number of a part. See `labels.md`.

## strip

See `strip.md`.

## shares

```rust
pub fn shares(s: &Sheet) -> Vec<f32>
```

Each row's share of the whole, 0 to 1. Numbers below zero count as 0. The whole is the sum, or `most` when that is larger, and then the rest of the chart stays empty.
