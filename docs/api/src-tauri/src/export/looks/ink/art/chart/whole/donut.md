# src-tauri/src/export/looks/ink/art/chart/whole/donut.rs

## HOLE

The share of the radius that the hole of a donut takes unless `thick` is set. `thick` is kept between 0 and 0.94.

## OPEN

How much of a full ring a gauge is.

## donut

```rust
pub fn donut(pen: &mut Pen, s: &Sheet)
```

A ring of parts that opens like a fan, with the list beside it. The number of the focused row, or of the only row, stands in the middle when the hole has room.

## gauge

```rust
pub fn gauge(pen: &mut Pen, s: &Sheet)
```

The first row as a ring filled towards `most`, 100 by default, with the number in it.
