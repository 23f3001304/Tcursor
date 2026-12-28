# src-tauri/src/export/looks/ink/art/draw/line.rs

Lines through points: parts of them, dashes, ends, and the way from one box to another.

## MOST_DASHES

The most dashes of one line. Longer lines get longer gaps.

## TIP

How many times the line width the size of an end is.

## LEAST_TIP

The least size of an end, in units.

## long

The length of a line.

## far

The distance of two points.

## between

```rust
pub fn between<const N: usize>(line: &[[f32; N]], from: f32, to: f32) -> Vec<[f32; N]>
```

The piece of a line between two lengths from its start.

## point

The point at a share of the length, 0 to 1.

## Stroke

```rust
pub struct Stroke {
    pub wide: f32,
    pub dash: Option<[f32; 2]>,
    pub draw: f32,
    pub tips: [Tip; 2],
    pub paint: Paint,
}
```

`draw` is the share of every line that is drawn. `tips` are the begin and the end.

## tip

One end of a line.

## strokes

```rust
pub fn strokes(pen: &mut Pen, lines: &[Vec<P2>], s: &Stroke)
```

Draws lines as far as they are drawn, with dashes and ends. The ends move with the drawn head.

## link

```rust
pub fn link(a: Frame, b: Frame, way: Way, room: f32) -> Vec<P2>
```

The way from box `a` to box `b`, with `room` free at both ends. The wider gap between the boxes decides whether it leaves to the side or upward and downward.

## curve

A point of a cubic curve.

## rounded

```rust
pub fn rounded<const N: usize>(line: &[[f32; N]], by: f32) -> Vec<[f32; N]>
```

A line with corners rounded by `by`, at most half of the shorter piece at a corner.
