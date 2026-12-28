# src-tauri/src/edit/art/row.rs

One line of a table: a name, its number and more numbers for further columns. Charts and copies (`many`) read them.

A row can be written in four ways in JSON: an object, a list such as `["May", 12, 14]`, a name alone, or a number alone. In a list the first string is the name and the numbers fill `value` and then `more`, wherever they stand. An object with an unknown key is refused.

## MAX_ROWS

```rust
pub const MAX_ROWS: usize = 400;
```

The most rows of one table. More are cut off.

## MAX_MORE

```rust
pub const MAX_MORE: usize = 60;
```

The most numbers after the first one.

## MAX_NAME

```rust
pub const MAX_NAME: usize = 160;
```

The most characters of `name` and of `note`.

## Row

```rust
pub struct Row { pub name: String, pub value: f32, pub more: Vec<f32>, pub tone: String, pub icon: String, pub note: String, pub asset: String }
```

`tone` is a colour of its own, which a chart and a part with the colour `row` use. `icon` is the name of a sign, and `note` further words, shown with `{note}`. `asset` is a picture, for a part whose `asset` is `row`.

## Whole

A row written as an object.

## Raw

The four ways to write a row.

## Row::at

```rust
pub fn at(&self, column: usize) -> f32
```

The number of a column, 0 being `value`. A column the row does not have is 0.

## Row::columns

```rust
pub fn columns(&self) -> usize
```

How many numbers it has, at least 1.

## Row::tidy

```rust
pub fn tidy(&mut self)
```

Turns numbers that are not finite into 0 and cuts lists and words to their limits.
