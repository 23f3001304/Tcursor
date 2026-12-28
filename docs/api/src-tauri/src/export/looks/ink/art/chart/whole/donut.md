# src-tauri/src/export/looks/ink/art/chart/whole/donut.rs

## HOLE

The share of the radius that the hole of a donut takes unless `thick` is set. `thick` is kept between 0 and 0.94.

## OPEN

How much of a full ring a gauge is.

## donut

```rust
pub fn donut(pen: &mut Pen, s: &Sheet)
```

A ring of parts that opens like a fan, with the names of the parts on both sides. The number of the focused row, or of the only row, stands in the middle when the hole has room.

## Beside

```rust
struct Beside { i: usize, way: [P2; 3], at: P2, side: Side, room: f32, wide: f32 }
```

What stands beside a part of the ring: which part it is, the line that leads to it, where its words begin, and the room they have and need.

## beside

```rust
fn beside(s: &Sheet, mid: P2, r: f32, middles: &[f32]) -> Vec<Beside>
```

The names on both sides of a ring of radius `r`, each as near to its part as the others let it. `middles` are the angles of the middles of the parts. `donut` asks again with a smaller ring until every name has the room it needs.

## TICKS

The steps of the fine scale in a gauge.

## gauge

```rust
pub fn gauge(pen: &mut Pen, s: &Sheet)
```

The first row as a ring filled towards `most`, 100 by default, with the number in it.
