# src-tauri/src/export/looks/ink/art/part/mod.rs

Draws the parts of a drawing in order: copies, coming and going, opacity and pose, then the part itself.

**Following one another.** A way in or out with `each` above 0 is not applied to the group or drawing that has it. It is handed to its parts, which set off `each` seconds apart: in order for coming, in reverse order for going. A part's own `come` or `go` wins over the handed one. Copies follow each other the same way.

## moved

What coming and going do. See `moved.md`.

## MOST

```rust
const MOST: usize = 9000;
```

When this many quads are drawn, the rest of the drawing is left out.

## GROWS

```rust
const GROWS: f32 = 1.4;
```

The seconds in which bars grow and numbers count when the part does not come by `draw`.

## Over

```rust
struct Over<'a> { come: Option<&'a Move>, go: Option<&'a Move>, late: f32, soon: f32, since: f32 }
```

What a part takes over from the group around it: the handed ways, how much later it comes (`late`) and earlier it goes (`soon`), and when the group set off.

## Sheet

The places of all parts, for links and riders.

## sheet

```rust
pub fn sheet<'a>(pen: &mut Pen, l: &Live<'a>, come: Option<&'a Move>, go: &'a Move)
```

Draws the whole drawing.

## laid

```rust
pub fn laid(m: &Many, i: usize, n: usize, [_, _, w, h]: Frame) -> [f32; 2]
```

How far copy `i` stands from the first. A ring begins at the top and goes clockwise around the part's own place.

## Sheet::many

Several parts, each with its delay.

## Sheet::copies

A part as often as its `many` says.

## Sheet::one

```rust
fn one(&self, pen: &mut Pen, p: &'a Part, l: &Live<'a>, over: Over<'a>)
```

One part: its way in and out, how far it has grown, its opacity, the line it rides on, and its turning, tipping, flipping and scale around `about` or its middle. A part that cannot be seen is left out with what is inside.

## Sheet::inside

What the kind draws. `solid` draws nothing.
