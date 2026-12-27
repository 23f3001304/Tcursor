# src-tauri/src/export/looks/ink/atlas/draw/outline.rs

The outline of a letter as short straight pieces.

## P

```rust
pub type P = [f32; 2];
```

A point in texels.

## Edge

```rust
pub type Edge = [P; 2];
```

A straight piece from one point to another.

## edges

```rust
pub fn edges(font: &FontRef, id: GlyphId, k: f32) -> Vec<Edge>
```

The outline of a letter, with its curves cut into pieces that lie no more than 0.02 texels beside them. y goes down.

## one_way

```rust
fn one_way(mut edges: Vec<Edge>) -> Vec<Edge>
```

Turns an outline around if it goes the other way. Layers of an emoji that lie on each other must not cancel each other.

## one

```rust
pub fn one(p: &Part, id: u16, em: f32) -> Vec<Edge>
```

One outline of a part, with `em` texels in an em of the letter it belongs to.

## drawn

```rust
pub fn drawn(parts: &[Part], em: f32) -> Vec<Edge>
```

All outlines of these parts.

## outline

```rust
pub fn outline(g: &Glyph, em: f32) -> Vec<Edge>
```

The outline of a letter, whether it comes from a font (in its cut), is put together, or was drawn (`letters/fonts/drawn.md`). A drawn one that is no longer kept is empty.

## around

```rust
pub fn around(edges: &[Edge], [x, y]: P) -> i32
```

How often the outline goes around a point. 0 is outside.

## touch

```rust
pub fn touch(a: &[Edge], b: &[Edge]) -> bool
```

Whether two outlines meet. Letters that hang together often only share an edge, so one of them is moved a little to both sides.

## meet

```rust
fn meet(all: &[Edge], own: usize) -> bool
```

Whether an edge of the first `own` ones crosses one of the others.

## shell

```rust
pub fn shell(edges: &[Edge]) -> Vec<Edge>
```

The pieces that part ink from paper. Many fonts draw a letter as shapes that lie on each other; the edges inside of the ink would show as lines in outlines and shadows.
