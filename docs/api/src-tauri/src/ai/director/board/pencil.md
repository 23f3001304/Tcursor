# src-tauri/src/ai/director/board/pencil.rs

A pencil on paper: lines as a hand draws them, fills and letters, all cut at the edge of the part that is drawn in.

## P

```rust
pub type P = [f32; 2];
```

A point, in pixels.

## Tone

```rust
pub type Tone = [u8; 3];
```

A colour: red, green, blue.

## Edges

```rust
pub type Edges = [f32; 4];
```

Left, top, right and bottom.

## STEP

```rust
const STEP: f32 = 12.0;
```

The length of the pieces a line is drawn in, in pixels.

## Pencil

```rust
pub struct Pencil
```

How a line looks: its colour, its width, how much of it covers, and how far the hand leaves the line (`loose`).

## Paper

```rust
pub struct Paper
```

The picture that is drawn on, and the part of it that may be drawn in now.

## cut

```rust
fn cut(shape: Vec<P>, axis: usize, at: f32, upper: bool) -> Vec<P>
```

The part of a shape on one side of a straight line across (`axis` 0) or down (1).

## turned

```rust
fn turned(shape: &[P]) -> f32
```

Above 0 or below it, by the way round in which a shape is drawn.

## by_hand

```rust
fn by_hand(points: &[P], loose: f32, seed: f32) -> Vec<P>
```

A line in short pieces that sway a little to its sides. The same `seed` gives the same line.

## Paper::new

```rust
pub fn new(w: u32, h: u32, tone: Tone) -> Self
```

An empty sheet of one colour.

## Paper::within

```rust
pub fn within(&mut self, part: Edges, draw: impl FnOnce(&mut Self))
```

Draws only within a part of it.

## Paper::shapes

```rust
fn shapes(&mut self, all: &[Vec<P>], tone: Tone, much: f32)
```

Fills several shapes as one, so that where they lie over each other they do not get darker.

## Paper::fill

```rust
pub fn fill(&mut self, shape: &[P], tone: Tone, much: f32)
```

Fills one shape.

## Paper::line

```rust
pub fn line(&mut self, points: &[P], p: &Pencil, seed: f32)
```

A line through points, drawn by hand.

## Paper::dashes

```rust
pub fn dashes(&mut self, points: &[P], p: &Pencil, seed: f32)
```

The same in short dashes.

## Paper::arrow

```rust
pub fn arrow(&mut self, a: P, b: P, p: &Pencil)
```

A line with a tip at `b`. Nothing when the two points lie together.

## Paper::write

```rust
pub fn write(&mut self, f: &FontRef, at: P, px: f32, text: &str, tone: Tone, much: f32)
```

One line of writing. `at` is where it begins, on its base line.

## Paper::note

```rust
pub fn note(&mut self, at: P, px: f32, text: &str, tone: Tone)
```

Small letters of a note.

## Paper::letters

```rust
pub fn letters(&mut self, box: Edges, text: &str, tone: Tone, much: f32)
```

Heavy letters that fill a box as far as their lines go.

## width

```rust
pub fn width(text: &str, px: f32) -> f32
```

How wide a note is.

## wrapped

```rust
pub fn wrapped(text: &str, px: f32, wide: f32, most: usize) -> Vec<String>
```

A note in lines of at most `wide` pixels. When it needs more than `most`, the last one ends with three dots.

## oval

```rust
pub fn oval(box: Edges) -> Vec<P>
```

The outline of an oval, closed.

## frame

```rust
pub fn frame(box: Edges) -> Vec<P>
```

The outline of a box, closed.
