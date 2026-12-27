# src-tauri/src/export/looks/ink/art/part/mod.rs

Draws the parts of a drawing in order: copies, coming and going, opacity and pose, then the part itself. The delays and copies are worked out in `due.md`.

**Following one another.** A way in or out with `each` above 0 is not applied to the group or drawing that has it. It is handed to its parts, which set off `each` seconds apart: in order for coming, in reverse order for going. A part's own `come` or `go` wins over the handed one. Copies follow each other the same way.

## due

When each part comes and goes. See `due.md`.

## moved

What coming and going do. See `moved.md`.

## MOST

```rust
const MOST: usize = 9000;
```

When this many quads are drawn, the rest of the drawing is left out.

## Sheet

The places of all parts, for links and riders.

## sheet

```rust
pub fn sheet<'a>(pen: &mut Pen, l: &Live<'a>, come: Option<&'a Move>, go: &'a Move)
```

Draws the whole drawing.

## Sheet::many

Several parts, each with its delay.

## Sheet::one

```rust
fn one(&self, pen: &mut Pen, p: &'a Part, l: &Live<'a>, over: Over<'a>)
```

One part: its way in and out, how far it has grown, its opacity, the line it rides on, and its turning, tipping, flipping and scale around `about` or its middle. A `solid` part or a model is handed to `stage::single` instead, since a body turns in space. A part that cannot be seen is left out with what is inside.

## Sheet::inside

What the kind draws.
