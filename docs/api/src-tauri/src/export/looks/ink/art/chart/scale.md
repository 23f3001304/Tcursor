# src-tauri/src/export/looks/ink/art/chart/scale.rs

The scale of line charts.

## ends

```rust
pub fn ends(s: &Sheet, columns: usize) -> [f32; 2]
```

The lowest and highest value of the scale, on round steps. An `area` chart and numbers near zero start at zero or below. Numbers far from zero start near the lowest one. `plot.least` and `plot.most` override the ends.

## apart

```rust
pub fn apart(at: &mut [f32], room: f32, top: f32, low: f32)
```

Moves heights of labels so that they are at least `room` apart where the space between `top` and `low` allows.

## Field

```rust
pub struct Field { pub on: [f32; 4], pub ends: [f32; 2], pub columns: usize }
```

The area of the lines: its box, the ends of the scale and the number of columns.

## Field::at

The point of a value in column `c`.

## left

```rust
pub fn left(s: &Sheet, ends: [f32; 2]) -> f32
```

The room for the numbers of a scale on its left, 0 without a grid.

## scale

```rust
pub fn scale(pen: &mut Pen, s: &Sheet, f: &Field)
```

The ground line, the grid with its numbers when `grid` is set, and as many column names as fit side by side. The last name is always one of them, and each has a short mark.
