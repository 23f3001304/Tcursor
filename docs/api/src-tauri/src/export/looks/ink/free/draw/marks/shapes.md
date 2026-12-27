# src-tauri/src/export/looks/ink/free/draw/marks/shapes.rs

How each shape of a mark is drawn around 0, 0. Lines are drawn as far as `part` says.

## ROUND

```rust
const ROUND: usize = 72;
```

The points of a ring.

## cut

```rust
fn cut(points: &[P2], part: f32) -> Vec<P2>
```

The first part of a line, as long as that share of the whole.

## ellipse

```rust
fn ellipse([w, h]: P2, from: f32, round: f32, wobble: f32) -> Vec<P2>
```

A ring from the angle `from`, `round` times around. `wobble` makes it look drawn by hand.

## outline

```rust
fn outline([w, h]: P2, round: f32) -> Vec<P2>
```

Around a box from the middle of its top, clockwise.

## HAND

```rust
const HAND: [P2; 7]
```

The arrow of a mouse, one unit high, with its tip at 0, 0.

## Placed::shape

```rust
pub(super) fn shape(&self, pen: &mut Pen, em: f32)
```

Draws the shape of the mark.

## Placed::head

```rust
fn head(&self, pen: &mut Pen, line: &[P2], p: Paint)
```

The head of an arrow, along the last piece of its line.

## Placed::hand

```rust
fn hand(&self, pen: &mut Pen, high: f32)
```

The arrow of a mouse with its rim and shadow.
