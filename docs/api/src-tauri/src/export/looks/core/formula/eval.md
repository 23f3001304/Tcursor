# src-tauri/src/export/looks/core/formula/eval.rs

Works formulas out on the CPU. The shader version is in `wgsl.rs` and `help.wgsl`, and the two must agree.

Division by almost 0 divides by 0.000001. `sqrt` of a negative number is 0, `log` takes at least 0.000001, `exp` at most 14, and `pow` uses the size of its base without the sign. Every value is kept between -1000000 and 1000000, in a drawing up to a million times a million, and anything that is not a finite number becomes 0.

## rand

```rust
pub(super) fn rand(x: f32, y: f32) -> f32
```

A fixed chance from 0 to 1 for a pair of numbers, made with whole number arithmetic so the CPU and the GPU get the same value. Inputs are rounded to steps of 1/256.

## noise

```rust
fn noise(x: f32, y: f32) -> f32
```

Smooth chance from 0 to 1 around 0.5. Each corner of the grid has a slope of its own, so no squares show.

## fbm

```rust
fn fbm(mut x: f32, mut y: f32) -> f32
```

Four layers of `noise`, each finer and weaker. Every layer is turned a little so the grids do not lie on each other.

## soft

```rust
fn soft(a: f32, b: f32, x: f32) -> f32
```

`smoothstep`: 0 at `a`, 1 at `b`. Also works when `a` is above `b`.

## part

```rust
fn part(v: f32, most: f32) -> f32
```

`mod` that takes the sign of `most`.

## From

```rust
pub struct From<'a> { pub names: &'a [f32], pub table: Table<'a>, far: f32 }
```

What a formula is worked out from: the values of its names, the table of the drawing, and how large a number can get.

## work

```rust
fn work(f: Fun, v: [f32; MOST], many: usize, table: &Table) -> f32
```

One function call. `many` is how many values were written, which changes `atan`, `clamp` and `fill`. Functions not listed here are in `more.rs`, and those of a drawing in `table.rs`.

## Node::eval

```rust
pub fn eval(&self, from: &From) -> f32
```

The value of this part. A name beyond the list is 0.

## Formula::eval

```rust
pub fn eval(&self, names: &[f32]) -> f32
```

Works out the steps in order, then the result. `names` are in the order the formula was read with.

## Formula::reading

```rust
pub fn reading(&self, names: &[f32], table: Table) -> f32
```

The same for a formula of a drawing, which may ask for its table.
