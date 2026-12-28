# src-tauri/src/ai/director/board/things.rs

Draws one thing of a frame by what it is made of: a photo as a box with a cross, footage with a play sign, data as sticks, light as rings, and so on. Things in front have thick dark lines, those at the back thin pale ones.

## LEAD

```rust
pub const LEAD: Tone
```

The colour of the pencil.

## LABEL_PX

```rust
const LABEL_PX: f32 = 14.0;
```

The size of a label.

## PAPER

```rust
const PAPER: Tone
```

The colour of the paper, also behind a label.

## Spot

```rust
pub struct Spot
```

From the sheet to a place on the paper: where its corner is, and pixels for each unit.

## Spot::edges

```rust
pub fn edges(&self, b: [f32; 4]) -> Edges
```

A box of the sheet on the paper.

## middle

```rust
pub fn middle(e: Edges) -> P
```

The middle of a box.

## outlines

```rust
pub fn outlines(t: &Thing, e: Edges) -> Vec<Vec<P>>
```

The outlines of a thing where it stands: its own path, stretched over its box, or else an oval or a box.

## part

```rust
fn part(e: Edges, x: f32, y: f32) -> P
```

A point of a box, both from 0 to 1.

## label

```rust
fn label(paper: &mut Paper, e: Edges, text: &str)
```

What a thing is, in its upper left corner, or beside it when the label is larger than the thing. It never leaves the frame.

## draw

```rust
pub fn draw(paper: &mut Paper, t: &Thing, spot: &Spot, seed: f32)
```

One thing with its label. Letters are drawn as they are.
