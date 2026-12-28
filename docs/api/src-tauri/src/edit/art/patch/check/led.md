# src-tauri/src/edit/art/patch/check/led.rs

The checks of what is led by formulas: the beats of a drawing, how many copies a table makes, and the way of a line.

## beats

```rust
pub fn beats(art: &Art) -> Result<(), String>
```

Every beat has a plain name that formulas do not know already, a number that can be read, and does not build on itself.

## deep

```rust
fn deep(art: &Art, name: &str, so_far: usize) -> usize
```

How many beats this one builds on, one behind the other. A circle reaches `BEATS_DEEP`.

## copies

```rust
pub fn copies(m: &Many, rows: &[Row]) -> Result<(), String>
```

Refuses more than `MAX_COPIES` and says how large `units` has to be.

## line

```rust
pub fn line(art: &Art, p: &Part) -> Result<(), String>
```

A line has two points or a `curve` of two to four formulas.
