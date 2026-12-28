# src-tauri/src/export/looks/core/formula/more.rs

The second half of the functions on the CPU: easings, turns, shapes, print patterns, cells and the machine font. Their shader twins are in `help.wgsl`.

## FINE

```rust
const FINE: f32 = 0.001;
```

The width of an edge for `fill` with one value. A shader knows the size of a pixel and can do better.

## SIGNS

```rust
const SIGNS: [[u32; 2]; 12] = ..;
```

The signs `.:-/+x=o%#@` and a blank, ordered from empty to full, as 5 by 7 dots in two numbers. Must match `f_signs` in `help.wgsl`.

## out

```rust
fn out(x: f32) -> f32
```

Fast at the start, long rest at the end.

## snap

```rust
fn snap(x: f32) -> f32
```

Slow at both ends and very fast in the middle.

## boxed

```rust
fn boxed([x, y, w, h, r, _]: [f32; 6]) -> f32
```

Distance to the edge of a box around 0 with half width `w`, half height `h` and corner radius `r`.

## seg

```rust
fn seg([x, y, ax, ay, bx, by]: [f32; 6]) -> f32
```

Distance from a point to the line piece from `a` to `b`.

## dither

```rust
fn dither(x: f32, y: f32) -> f32
```

The threshold of an 8 by 8 ordered dither, 0 to 1, for whole column and row numbers.

## cells

```rust
fn cells(x: f32, y: f32) -> [f32; 2]
```

The distance to the middle of the nearest irregular cell (cells are about 1 wide) and a fixed chance for that cell.

## glyph

```rust
fn glyph(n: f32, u: f32, v: f32) -> f32
```

1 on a dot of the sign that is `n` full (0 to 1) at the place `u`, `v` from 0 to 1, else 0.

## more

```rust
pub fn more(f: Fun, v: [f32; MOST], many: usize) -> Option<f32>
```

The functions `work` in `eval.rs` hands on. The picture functions give 0.5 here, because the CPU cannot see the picture.

## CHARS

The bits of the digits and letters for `char_at`, seven rows of five dots. The same numbers stand in `help.wgsl`.

## char_at

```rust
fn char_at(n: f32, u: f32, v: f32) -> f32
```

Whether sign `n` has a dot at this place in it. Numbers behind the last sign begin again.

## dots

```rust
fn dots(which: [u32; 2], u: f32, v: f32) -> f32
```

Whether a sign with these bits has a dot at a place from 0 to 1. The sixth column and the eighth row are the gap to the next sign.
