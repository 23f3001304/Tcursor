# src-tauri/src/export/looks/ink/art/chart/lines/mod.rs

Lines and areas over time.

## dots

See `dots.md`.

## heat

See `heat.md`.

## single

See `single.md`.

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

One line for each row, drawn from the left, with its last number and its name at its end, one over the other when there is room. A focused row lies on top and is stronger. A table with one number in each row goes to `single`.

## BIG

How large the last number of a line is beside its name.

## limit

```rust
fn limit(pen: &mut Pen, s: &Sheet, f: &Field)
```

The dashed line of `plot.mark`, with its name over its beginning.

## line

```rust
fn line(pen: &mut Pen, s: &Sheet, f: &Field, points: &[P2], c: Rgb, strong: bool, q: f32)
```

One line as far as `q`, with its field for `area` and a dot at its head when `strong`.
