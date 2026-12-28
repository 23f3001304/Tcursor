# src-tauri/src/export/looks/ink/art/chart/bars/race.rs

## SEEN

The most bars that are shown.

## BEFORE

The seconds at the start during which the first period stands.

## AFTER

The seconds at the end during which the last period stands.

## SWAP

How many seconds two bars take to change places.

## above

```rust
fn above(d: &[f32], now: f32, half: f32) -> f32
```

How much of the time from `now - half` to `now + half` the line through the heights `d` is above zero, from 0 to 1. `d` has one height for each period, and times are counted in periods. The middle of that time counts most, so a bar sets off and lands softly.

## race

```rust
pub fn race(pen: &mut Pen, s: &Sheet)
```

Bars that pass one another while the columns go by, spread over the block between `BEFORE` and `AFTER`. Values between two columns are mixed. A bar's place is the number of bars ahead of it, each counted by how much of the last and the next moment it is ahead, so two bars change places in `SWAP` seconds however close they are, and stand still in full places before and after. The name of the period stands large in the lower right.
