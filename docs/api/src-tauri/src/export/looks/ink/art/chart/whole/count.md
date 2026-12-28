# src-tauri/src/export/looks/ink/art/chart/whole/count.rs

## SIDE

The fields on each side of a waffle.

## MOST

The most dots of a `people` chart.

## fields

```rust
fn fields(shares: &[f32], all: usize) -> Vec<usize>
```

How many of `all` fields each part gets. Together they are as many as the parts are of the whole, so rounding each part loses nothing.

## waffle

```rust
pub fn waffle(pen: &mut Pen, s: &Sheet)
```

A hundred fields filled from the lower left. Beside them, at the height of its own fields, stands what each part is.

## field

Where the field `i` lies.

## people

```rust
pub fn people(pen: &mut Pen, s: &Sheet)
```

So many of so many, from the first row. The total is `most`, 10 by default, from 1 to 100. The row's `value` is how many wear its colour. Each is a dot, or the icon of the row.
