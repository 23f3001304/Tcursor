# src-tauri/src/edit/art/num.rs

A number of a drawing that may change over time. In JSON it is one of three things: a number, a string with a formula (`"sin(t * 3) * 20"`), or a list of keys (`[[0, 300], [1, 60, "out"]]`).

The formula language is the one of `export/looks/core/formula`. What the names mean is worked out in `export/looks/ink/art/live.md`.

## NAMES

```rust
pub const NAMES: &[&str; 14]
```

What a formula may name. The order must match the values that `Live::say` hands to the formula.

- `t`, `left`, `len`: seconds since the start, seconds until the end, the whole length.
- `p`: how far the part has come in, 0 to 1. A springy way in can go past 1.
- `grow`: how far numbers have counted, 0 to 1, fast at first.
- `i`, `n`, `j`: the number of this copy from 0, how many copies there are, and the number in the copies around these.
- `r`: a chance number of this copy, the same in every frame.
- `v`, `v2`, `v3`: the first three numbers of the copy's row.
- `most`, `sum`: the largest first number of the table and all of them added.

## ALONG

```rust
pub const ALONG: &[&str; 15]
```

The names for what lies along something: those of `NAMES` and `u`. For the two formulas of a line it goes from 0 at its start to 1 at its end. For the `weight`, `stretch` and `slant` of words it is the place of a letter in its text, 0 for the first and 1 for the last.

## MAX_BEATS

```rust
pub const MAX_BEATS: usize = 16;
```

How many numbers of its own a drawing can name.

## BEATS_DEEP

```rust
pub const BEATS_DEEP: usize = 5;
```

How many of them can build on one another in a row.

## MAX_KEYS

```rust
pub const MAX_KEYS: usize = 24;
```

## FAR

```rust
pub const FAR: f32 = 100_000.0;
```

The bound of places and angles.

## Raw

```rust
enum Raw {
    Eased(When, f32, Ease),
    Plain(When, f32),
}
```

A key as JSON has it: `[at, to]` or `[at, to, ease]`.

## Key

```rust
pub struct Key {
    pub at: When,
    pub to: f32,
    pub ease: Ease,
}
```

The value `to` at the second `at`. A negative `at` counts from the end of the block. `ease` is the shape of the way that leads to this key, `smooth` when it is not given. A `smooth` key is written without it. `at` may be a word of the narration, see `when.md`.

## Num

```rust
pub enum Num { Is(f32), Says(String), Keys(Vec<Key>) }
```

A fixed value, a formula, or keys.

## Num::check

```rust
pub fn check(&self, names: &[&str]) -> Result<(), String>
```

`names` are those its formula may use. Refuses a value that is not finite, a formula that cannot be read or names something unknown, an empty list of keys, and more than `MAX_KEYS`.

## Num::tidy

```rust
pub fn tidy(&mut self, lo: f32, hi: f32)
```

Brings a fixed value and the values of keys into the range. A formula is left as it is, so what it gives is not bounded here.

## Num::fixed

```rust
pub fn fixed(&self) -> Option<f32>
```

The value of a fixed number. `None` for a formula and for keys.
