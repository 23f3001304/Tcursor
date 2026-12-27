# src-tauri/src/edit/art/shape/read.rs

Reads the `d` of an SVG path into lines and cubic curves. All letters are understood: quadratic curves and arcs become cubic ones.

## MAX_D

```rust
pub const MAX_D: usize = 40_000;
```

The longest `d`, in bytes.

## MOST_PIECES

```rust
const MOST_PIECES: usize = 4000;
```

The most commands in one path.

## Maker

The outline while it is built: where the pen is, and the control point that `S` and `T` mirror.

## Maker::add

Adds a piece. After a closed contour it begins a new one first.

## Maker::begin

Begins a contour.

## Maker::mirrored

The last control point mirrored at the current point, if the last command was of that kind, else the current point.

## Maker::quad

A quadratic curve as the cubic one that looks the same.

## Maker::arc

An SVG arc as cubic curves of at most a quarter turn each. A radius of 0 gives a straight line, and radii too small to reach the end are made larger, as SVG says.

## oval

```rust
pub fn oval([x, y]: P, [rx, ry]: P) -> Outline
```

An oval around a middle.

## wedge

```rust
pub fn wedge([x, y]: P, [outer, inner]: [f32; 2], from: f32, to: f32) -> Outline
```

A slice of a ring between two angles in radians, 0 at the top and clockwise. An `inner` of 0 makes a slice of a disc. It never goes all the way round: `to` stops just short of a full turn.

## read

```rust
pub fn read(d: &str) -> Result<Outline, String>
```

The outline, or why it cannot be read: too long, not beginning with `M`, an unknown letter, a missing number, or nothing drawn.
