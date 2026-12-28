# src-tauri/src/export/looks/ink/art/part/placed.rs

Draws a part in its place, on its way there from another drawing, or wherever the next drawing wants it.

## HIDDEN

```rust
const HIDDEN: f32 = 0.7;
```

The new part lies so far within the old one that still covers it, in units of the page, so its edge does not shine through.

## Sheet::placed

```rust
pub(super) fn placed(&self, pen: &mut Pen, p: &'a Part, l: &Live<'a>, at: Frame, trip: Option<Trip<'a>>, draw: impl Fn(&mut Pen, &Live<'a>, Frame))
```

Draws a part with `draw`. On a journey it is drawn between the two places, and what is left of the old part is noted for `draw_old`. While both are there, the new part has the shadow of both, because that of the old one would lie on the new one. Only when the new one cannot have a shadow, as a chart, the old one keeps its own. When the sheet is only asked where a part is, that is written down and nothing is drawn; when it is asked to draw a part elsewhere, everything else is left out. A clip of a group around it does not count on the way.

## Sheet::draw_old

```rust
pub(super) fn draw_old(&self, pen: &mut Pen, id: &str)
```

Draws what is left of the old parts that turn into this one, over all of its copies.
