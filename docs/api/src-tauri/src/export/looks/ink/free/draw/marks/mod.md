# src-tauri/src/export/looks/ink/free/draw/marks/mod.rs

The shapes that go with the words (`edit/words/marks.md`), placed for one moment. Those that are not in front are drawn behind the letters, the others over them.

## Placed

```rust
pub struct Placed<'a> { .. }
```

One mark where it is right now: its transform, size, corners, line, how much of it is drawn and seen, two colours, and the letters it belongs to.

## Part

```rust
struct Part { bits: Range<usize>, nth: usize, many: usize }
```

Letters that share one mark, and which of the parts they are.

## RIM

```rust
const RIM: f32 = 0.06;
```

How thick the line of a line shape is when nothing is said, in letter heights.

## Item::parts

```rust
fn parts(&self, m: &Mark) -> Vec<Part>
```

The parts a mark is drawn for. A mark for the accent is about the last word when the text has no starred word.

## Item::hung

```rust
fn hung(&self, rest: &Rest, now: &Moment, by: By, i: usize) -> (Solid, f32)
```

The transform of what the mark belongs to, and its opacity from the movement.

## Item::marks

```rust
pub(super) fn marks(&self, pen: &mut Pen, rest: &Rest, now: &Moment, ready: &[Ready]) -> Vec<Placed<'_>>
```

All marks of the text at this moment.

## Item::placed

```rust
fn placed<'a>(&self, pen: &mut Pen, rest: &Rest, now: &Moment, there: &[f32], m: &'a Mark, p: Part) -> Option<Placed<'a>>
```

Works the formulas of one mark out. `there` is how much of each letter is there, from which come `p`, `rows` and the place of the last letter. `None` when it lies behind the eye.

## Placed::hold

```rust
pub fn hold(&self, all: &mut [Ready])
```

Cuts the letters of a mark that `holds` them off at its edge.

## Placed::draw

```rust
pub fn draw(&self, pen: &mut Pen, em: f32)
```

Draws it. Nothing for one that cannot be seen.

## shapes

The shapes themselves. See `shapes.md`.
