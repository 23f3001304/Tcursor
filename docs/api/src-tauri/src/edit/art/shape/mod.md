# src-tauri/src/edit/art/shape/mod.rs

Outlines of lines and curves, and the matrices that move them. Paths of parts, icons and imported SVG all end up here.

## read

Reads the `d` of an SVG path. See `read.md`.

## P

```rust
pub type P = [f32; 2];
```

## Matrix

```rust
pub type Matrix = [f32; 6];
```

`a, b, c, d, e, f` as in SVG: `x' = a x + c y + e`, `y' = b x + d y + f`.

## SAME

The matrix that changes nothing.

## put

```rust
pub fn put(m: &Matrix, [x, y]: P) -> P
```

A point moved by a matrix.

## after

```rust
pub fn after(m: &Matrix, n: &Matrix) -> Matrix
```

One matrix that does `n` first and then `m`.

## Piece

```rust
pub enum Piece { Line(P), Curve(P, P, P) }
```

A straight piece to a point, or a cubic curve with two control points and its end.

## Contour

```rust
pub struct Contour { pub start: P, pub pieces: Vec<Piece>, pub closed: bool }
```

## Outline

```rust
pub struct Outline(pub Vec<Contour>);
```

## MOST

The most straight pieces one curve is cut into.

## between

The point a share of the way from one point to another.

## on_curve

The point of a cubic curve at `t`.

## Contour::flat

```rust
pub fn flat(&self, by: f32) -> Vec<P>
```

Straight pieces no further than `by` from the curves. A closed contour ends at its start again.

## Contour::reversed

The same contour going the other way round.

## Contour::moved

The contour with a matrix applied.

## said

A number with two decimals at most, without `-0`.

## Outline::moved

The outline with a matrix applied.

## Outline::flat

Every contour as a list of points.

## Outline::bounds

```rust
pub fn bounds(&self) -> Option<[f32; 4]>
```

Left, top, right and bottom of what it covers. `None` for an empty outline.

## Outline::write

```rust
pub fn write(&self) -> String
```

The outline as a `d` string with only `M`, `L`, `C` and `Z`.
