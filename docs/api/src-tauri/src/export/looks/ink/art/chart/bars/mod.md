# src-tauri/src/export/looks/ink/art/chart/bars/mod.rs

Bars that lie: names on the left, numbers at their ends. Also the lollipop, and a race whose table has one column.

## funnel

See `funnel.md`.

## over

Bars under their names. See `over.md`.

## race

See `race.md`.

## stacked

See `stacked.md`.

## up

Columns. See `up.md`.

## THICK

How much of its row a bar takes unless `thick` is set.

## ROOMY

With so much room for each bar, in sizes of the letters, `across` hands on to `over`.

## across

```rust
pub fn across(pen: &mut Pen, s: &Sheet)
```

Bars grow from zero, numbers below zero to the left. The scale ends at `most`, and larger bars are cut there. An icon of a row stands before its name.
