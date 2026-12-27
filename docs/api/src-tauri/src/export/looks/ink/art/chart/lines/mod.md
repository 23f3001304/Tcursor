# src-tauri/src/export/looks/ink/art/chart/lines/mod.rs

Lines and areas over time.

## dots

See `dots.md`.

## heat

See `heat.md`.

## slope

See `slope.md`.

## FIELD

The opacity of the field under an `area` line at its top.

## tone

The colour of line `i`.

## lines

```rust
pub fn lines(pen: &mut Pen, s: &Sheet)
```

One line for each row, drawn from the left, with its name and last number at its end. A focused row lies on top and is stronger. A table with one number in each row goes to `single`.

## one

```rust
fn one(pen: &mut Pen, s: &Sheet, f: &Field, points: &[P2], c: Rgb, strong: bool, q: f32)
```

One line as far as `q`, with its field for `area` and a dot at its head when `strong`.

## single

```rust
fn single(pen: &mut Pen, s: &Sheet)
```

One line whose periods are the row names, in `accent`. The number moves with the head of the line, and the values of focused rows stay where the line passed them.
