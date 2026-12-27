# src-tauri/src/export/looks/ink/art/chart/bars/race.rs

## SEEN

The most bars that are shown.

## BEFORE

The seconds at the start during which the first period stands.

## AFTER

The seconds at the end during which the last period stands.

## race

```rust
pub fn race(pen: &mut Pen, s: &Sheet)
```

Bars that pass one another while the columns go by, spread over the block between `BEFORE` and `AFTER`. Values between two columns are mixed. A bar's place is a soft count of the bars ahead of it, so two bars change places without a jump. The name of the period stands large in the lower right.
