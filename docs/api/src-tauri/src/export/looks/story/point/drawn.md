# src-tauri/src/export/looks/story/point/drawn.rs

Pointing looks drawn by hand: strokes made as points that the shader draws little by little.

## line

```rust
fn line(points: &[P2], wide: impl Fn(f32) -> f32, from: f32, to: f32) -> Ink
```

A stroke as `[x, y, width, when]` points, drawn between `from` and `to` of the whole drawing. A later stroke starts with a point of no width, which lifts the pen.

## bend

```rust
fn bend(a: P2, b: P2, c: P2, d: P2, n: usize) -> Vec<P2>
```

`n` points on a cubic Bezier curve.

## drawn

```rust
fn drawn(n: &Now, ink: Ink, p: f32) -> State
```

Puts the points into the state, scaled by the width setting. `a` fades the drawing out at the end.

## circle

```rust
pub fn circle(n: &Now) -> State
```

A ring, a frame or an underline around the box, by setting.

## arrow

```rust
pub fn arrow(n: &Now) -> State
```

An arrow to the box from the side where the window has the most room, with three shapes to choose.

## highlighter

```rust
pub fn highlighter(n: &Now) -> State
```

One marker stroke per line of text, at most four, guessed from the height of the box. The strokes are cards, with `up` as their progress.
