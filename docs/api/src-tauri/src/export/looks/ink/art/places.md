# src-tauri/src/export/looks/ink/art/places.rs

The box of every part, and the parts that links and riders look up.

## Frame

```rust
pub type Frame = [f32; 4];
```

Left, top, width, height.

## Read

Paths that were read, by their `d`.

## KEPT

The most paths that are remembered. When there are more, all are forgotten.

## path

```rust
pub fn path(d: &str) -> Option<Arc<Outline>>
```

The outline of a `d`, read once. A faulty one is remembered as `None`.

## size

The letter size of a part, 48 when it has none.

## frame

```rust
pub fn frame(p: &Part, l: &Live) -> Frame
```

The box of a part where it rests, in the units around it, without its turning, scale and coming. The usual sizes:

- stage and paper: the size of the sheet.
- box and oval 100 by 100, chart 800 by 480, icon 64.
- graphic: the size of its own sheet.
- picture and solid: the longer side of the asset is 400.

For these three, with only `w` or only `h` the other side follows its proportions.
- words with `w`: `w` wide from `x`. With `h` the box begins at `y`, without it it is 1.15 times the letter size for each line high and centred on `y`.
- words without `w`: a width guessed from the number of characters, placed by `side`, and centred on `y` unless `h` is given.
- path: the bounds of the outline, moved by `x`, `y`. Line: the bounds of its points.
- link: an empty box.
- group: `w` and `h` when both are given, else the box around its parts, links left out.

## Places

```rust
pub struct Places<'a> { .. }
```

Every part by id, with its box on the sheet and the corner its own place counts from.

## Places::of

```rust
pub fn of(l: &Live<'a>) -> Places<'a>
```

Filled only when a link or a rider is in the drawing. Copies are not listed one by one: a link to a copied part meets its first place.

## Places::walk

Adds the parts of one group.

## Places::get

One part by id.
