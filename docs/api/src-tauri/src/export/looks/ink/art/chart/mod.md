# src-tauri/src/export/looks/ink/art/chart/mod.rs

A `chart` part. Each sort of chart is one function that lays out its marks in the part's box from the table, for this moment. `kit/mod.md` holds what they share.

## bars

Bars, columns, race, funnel and stacked. See `bars/mod.md`.

## kit

What all charts use. See `kit/mod.md`.

## lines

Lines, slope, dots and heat. See `lines/mod.md`.

## scale

Scales of line charts. See `scale.md`.

## whole

Parts of a whole. See `whole/mod.md`.

## draw

```rust
pub fn draw(pen: &mut Pen, p: &Part, l: &Live, at: Frame)
```

Draws the chart of a part. Nothing is drawn without rows or in a box smaller than 1 unit. The chart is the same on both drawings of a moving page (`Live::still`), or two different numbers would lie over each other.
