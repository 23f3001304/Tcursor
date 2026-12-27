# src-tauri/src/edit/art/svg/walk.rs

Turns the elements of an SVG into parts. A group becomes a group, a box or oval that is not turned or skewed stays one, and everything else becomes a `path`. The `id` or `label` of an element becomes the id of its part, at most 60 characters, numbered when two are alike.

A small drawing is made larger until its longer side is 800 units, so that its numbers stay easy to change. A huge one is made smaller until it is 8000, the largest side of a sheet.

## MAX_USES

How deep `use` may lead through other `use` elements. This ends loops.

## Walk

The elements by id, the style rules, the ids taken and the parts counted.

## is

A fixed `Num` with two decimals.

## grows

How much a matrix makes lengths larger.

## upright

Whether a matrix only moves and stretches, without turning, skewing or mirroring.

## Walk::id

The id of the part for an element, or empty.

## Walk::outline

The outline of a shape element. A `rect` keeps its round corners.

## Walk::painted

A part with the fill, line, width and dashes of an element.

## Walk::shape

A shape as a part. `None` when it has neither fill nor line, or no size.

## Walk::words

A `text` element with its `tspan` lines. An SVG gives the baseline, a part the middle, so it is moved up by 0.35 of the size.

## Walk::one

```rust
fn one(&mut self, n: &'a Node, over: &Dress, m: &Matrix, uses: usize) -> Option<Part>
```

One element with what it inherits. Hidden and unknown elements give nothing, and so does everything after `MAX_ALL` parts. A group with one part and nothing of its own is replaced by that part.

## Walk::many

The parts of several elements.

## said_in

The words of a text element, one line for each piece.

## drawn

```rust
pub fn drawn(svg: &Node) -> Result<Drawn, String>
```

The whole file. The size is taken from `viewBox`, else from `width` and `height`, else 300 by 150. A file that draws nothing is refused.
