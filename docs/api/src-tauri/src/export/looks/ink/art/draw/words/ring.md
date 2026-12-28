# src-tauri/src/export/looks/ink/art/draw/words/ring.rs

Words that run around a circle: each letter is turned and stands at its own place on it.

## CLOSES

```rust
const CLOSES: [f32; 2] = [0.8, 1.15];
```

How near a line must be to the way round, as a part of it, so that it closes: its letters are spread or drawn together until both ends meet.

## GAP

```rust
const GAP: f32 = 0.3;
```

The gap between the last letter and the first, in ems.

## Ring

```rust
pub struct Ring { k: f32, far: f32, turns: f32 }
```

The circle around 0, 0, as large as the letters are set. `turns` is how far a letter is turned for every pixel that it stands beside the middle of its line.

## Ring::of

```rust
pub fn of(all: &Laid, far: f32) -> Option<Ring>
```

The circle for a laid text. `far` is its radius in the drawing: above 0 the middle of the line stands on top of the circle, below 0 on its ground, read from the left to the right. `None` without a radius or without letters.

## Ring::place

```rust
fn place(&self, x: f32) -> (f32, f32)
```

How far a letter is turned, and how far it is moved away from the middle.

## Ring::at

```rust
pub fn at(&self, [x, y]: [f32; 2]) -> [f32; 2]
```

Where a point of the straight line has come to, in the measure of the drawing. Words that pop up one by one grow around it.

## Ring::each

```rust
pub fn each(&self, pen: &mut Pen, p: &Put, on: Range<usize>, draw: impl Fn(&mut Pen, Range<usize>))
```

Draws letter after letter, each at its place.
