# src-tauri/src/export/looks/ink/art/draw/mod.rs

Boxes, ovals, lines, paths, links and icons of a drawing.

A box, and a full circle, are drawn as the pen's own shapes when nothing is left to draw and there are no dashes. Everything else is drawn from its outline.

## line

Lines, dashes, ends and links. See `line.md`.

## outline

The outline of a part. See `outline.md`.

## words

Words and numbers. See `words.md`.

## FINE

How far the straight pieces of a curve may lie from it, in page units.

## paint

```rust
pub fn paint(l: &Live, f: &Fill, [x, y, w, h]: Frame) -> Option<Paint>
```

A fill over a box. A run of colours goes through the middle of the box in its direction. `None` when no colour of it is known.

## soft_under

The shadow and the glow of an outline, drawn under it.

## boxed

A box with its shadow, glow and soft edge.

## soft_oval

An oval with a soft edge: a soft round one, pressed to the height of the box.

## shape

```rust
pub fn shape(pen: &mut Pen, p: &Part, l: &Live, places: &Places, drawn: f32)
```

Boxes, ovals, lines, paths and links. `drawn` is the share of the line that the way in and out leave. While a line is still being drawn, its filling waits and comes in over the last 40%. An oval with `part` below 1 is a slice of the oval, clockwise from the top. `soft` blurs the edge of every filled shape; a whole oval is drawn as a soft round shape. Lines and links are filled only when `fill` is set.

## ON

```rust
const ON: f32 = 8.0;
```

Paper without a size goes on for this many sheets to each side.

## GAP

```rust
const GAP: f32 = 40.0;
```

The usual room between two dots or lines, in units of the sheet.

## paper

```rust
pub fn paper(pen: &mut Pen, p: &Part, l: &Live)
```

A `paper` part: `fill` as the ground, if it has one, and dots or lines in the colour `line` (usually the tone `line`) with `size` as the gap and `thick` as their width, usually 4 for dots and 1.5 for lines. Without `w` or `h` it goes on in that direction. It is cut between two dots, so that nothing shifts when it ends somewhere else.

## sign

An `icon` part. `ink` is the usual colour and a twelfth of the width the usual line width. The name `row` takes the icon of the copy's row.

## mark

```rust
pub fn mark(pen: &mut Pen, name: &str, [x, y, w, h]: Frame, wide: f32, draw: f32, c: Paint)
```

One icon in a box. A filled icon fades in with `draw`, a lined one is drawn along its lines.
