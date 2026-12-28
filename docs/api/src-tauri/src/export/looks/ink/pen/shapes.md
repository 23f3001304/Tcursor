# src-tauri/src/export/looks/ink/pen/shapes.rs

The shapes of the pen. Edges are smooth at every size and angle; `shapes_cover_exactly_what_they_should` measures their area in pixels.

## sized

```rust
pub fn sized(x: f32, y: f32, w: f32, h: f32) -> [f32; 4]
```

A box from its left top corner and its size.

## about

```rust
pub fn about([x, y]: P2, w: f32, h: f32) -> [f32; 4]
```

A box around a point.

## fill

```rust
pub fn fill(&mut self, at: [f32; 4], round: f32, p: impl Into<Paint>)
```

A filled box with round corners.

## boxed

```rust
pub fn boxed(&mut self, at: [f32; 4], round: f32, e: Edge, p: Paint)
```

A box with round corners and an `Edge` of choice, for soft and glowing boxes.

## frame

```rust
pub fn frame(&mut self, at: [f32; 4], round: f32, wide: f32, p: impl Into<Paint>)
```

The edge of a box as a line.

## paper

```rust
pub fn paper(&mut self, at: [f32; 4], form: f32, [gap, wide]: [f32; 2], p: Paint)
```

A box full of dots (`form` 0), squares (1), lines (2) or little crosses (3), drawn as one shape: the pattern is worked out in `ink.wgsl`. The first one stands half a gap from the corner. What is thinner than a pixel gets paler instead of thinner, and seen from very far the pattern becomes an even tint, so a camera that flies back sees no flicker. `patterned_paper_is_as_dense_from_far_as_from_near` measures it.

## darkness

```rust
pub fn darkness(&self) -> f32
```

What a shadow is still worth while the pen fades. It goes before its card, or it would show through it as a grey tint.

## shade

```rust
pub fn shade(
    &mut self,
    [x0, y0, x1, y1]: [f32; 4],
    round: f32,
    by: f32,
    down: f32,
    alpha: f32,
)
```

The soft shadow of a box.

## card

```rust
pub fn card(&mut self, at: [f32; 4], round: f32, c: Rgb, lift: f32)
```

A filled box over its shadow. `lift` is how strong the shadow is.

## dot

```rust
pub fn dot(&mut self, at: P2, r: f32, p: impl Into<Paint>)
```

A filled circle.

## ring

```rust
pub fn ring(&mut self, at: P2, r: f32, wide: f32, p: impl Into<Paint>)
```

A circle as a line.

## arc

```rust
pub fn arc(&mut self, [x, y]: P2, r: f32, part: f32, wide: f32, p: impl Into<Paint>)
```

A part of a ring with round ends, clockwise from the top.

## line

```rust
pub fn line(&mut self, points: &[P2], wide: f32, p: impl Into<Paint>)
```

A line through these points with round ends and joints. A see-through line has no darker joints: every piece draws only its own side of the joint.

## line_shade

```rust
pub fn line_shade(&mut self, points: &[P2], wide: f32, by: f32, alpha: f32)
```

The soft shadow of a line.

## under

```rust
pub fn under(&mut self, points: &[P2], ground: f32, p: impl Into<Paint>)
```

What lies between a line and the ground, as in a chart.

## strip

```rust
pub fn strip(&mut self, one: &[P2], two: &[P2], p: impl Into<Paint>)
```

What lies between two edges, whose points lie across from each other. Pieces that follow each other share the way across and leave no gap; only the first and the last one end softly.

## corner

```rust
pub fn corner(&mut self, [a, b, c]: [P2; 3], p: impl Into<Paint>)
```

A triangle.
