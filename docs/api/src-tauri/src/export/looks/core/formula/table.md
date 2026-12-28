# src-tauri/src/export/looks/core/formula/table.rs

What a formula of a drawing can ask of the table and the sheet. With it hundreds of marks find their places by themselves: a row is stacked on the rows before it, a mark knows which row it belongs to, and a list knows its order. There is no version for shaders.

## Table

```rust
pub struct Table<'a> { pub rows: &'a [Row], pub size: [f32; 2] }
```

The rows a part reads and the size of the sheet in units.

## NEAR

```rust
const NEAR: f32 = 1e-4;
```

A number this near to a whole one is meant as that one.

## columns

```rust
pub fn columns(rows: &[Row]) -> usize
```

The most numbers any row has.

## every

All values of the table brought down to one, for the largest and the smallest.

## around

```rust
fn around(v: f32, n: usize) -> (usize, usize, f32)
```

The whole numbers on both sides of `v` and how far it is between them. Beyond the ends the ends hold.

## curve

```rust
fn curve(around: [f32; 4], [first, last]: [bool; 2], t: f32) -> f32
```

A soft way from the second of four values to the third. It lies flat where the values turn, so it never shows more than the largest or less than the smallest of them.

## value

```rust
fn value(rows: &[Row], row: f32, col: f32, soft: bool) -> f32
```

`val` and `flow`: the value at a place in the table, straight or soft between two of them.

## column

The values of one column.

## upto

```rust
fn upto(rows: &[Row], row: f32, col: f32) -> f32
```

The sum of the rows before this one. Of half a row it is half the value.

## larger

```rust
fn larger(rows: &[Row], row: f32, col: f32) -> impl Iterator<Item = f32>
```

The values that come before the one of this row when the largest is first. Equal ones keep their order, so that no two marks get the same place.

## row_at

```rust
fn row_at(rows: &[Row], amount: f32, col: f32) -> f32
```

The row in whose part an amount lies when all values stand end to end. Beyond the sum it is the last one.

## late

```rust
fn late(all: f32, place: f32, spread: f32) -> f32
```

How far one mark has come, 0 to 1 and soft at both ends, while that of all goes from 0 to 1. The one with `place` 0 sets off first, the one with 1 arrives last, exactly when all have arrived.

## told

```rust
pub fn told(f: Fun, [a, b, c, ..]: [f32; MOST], many: usize, table: &Table) -> f32
```

One call of these functions.
