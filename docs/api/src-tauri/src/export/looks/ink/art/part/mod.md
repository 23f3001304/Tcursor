# src-tauri/src/export/looks/ink/art/part/mod.rs

Draws the parts of a drawing in order: copies, coming and going, opacity and pose, then the part itself. The delays and copies are worked out in `due.md`.

**Following one another.** A way in or out with `each` above 0 is not applied to the group or drawing that has it. It is handed to its parts, which set off `each` seconds apart: in the same order for coming and for going. A part's own `come` or `go` wins over the handed one. Copies follow each other the same way.

## due

When each part comes and goes. See `due.md`.

## moved

What coming and going do. See `moved.md`.

## placed

Parts in their place or on the way there. See `placed.md`.

## MOST

```rust
const MOST: usize = 9000;
```

When this many quads are drawn, the rest of the drawing is left out.

## Sheet

The places of all parts, for links, riders and the camera, what is needed to see parts above or below the sheet by themselves, what ties the drawing to its neighbours, and what is still to be drawn of the parts that others were.

## sheet

```rust
pub fn sheet<'a>(pen: &mut Pen, l: &Live<'a>, page: Option<[f32; 2]>, (come, go): (Option<&'a Move>, &'a Move), ties: Ties<'a>)
```

Draws the whole drawing. `page` is what its camera fills, with the pen in the middle; without it the camera is not used. When something stays for the next drawing or comes from the one before, the way in and out of the whole drawing is handed to each of its parts.

## Sheet::many

Several parts, each with its delay. When only some parts are asked for, the others are left out. After a part comes what is left of the old one it was.

## Sheet::raised

```rust
fn raised(&self, pen: &mut Pen, p: &Part, l: &Live) -> bool
```

Moves the pen to the height `z` of a part that lies on the sheet itself. No when the camera is past it.

## Sheet::one

```rust
fn one(&self, pen: &mut Pen, p: &'a Part, l: &Live<'a>, over: Over<'a>)
```

One part: its way in and out, how far it has grown, its opacity, the line it rides on, and its turning, tipping, flipping and scale around `about` or its middle. A `solid` part or a model is handed to `stage::single` instead, since a body turns in space. A part that goes on from another drawing does not move by its own way in; `placed` takes it there. A part that cannot be seen is left out with what is inside.

## Sheet::inside

What the kind draws.
