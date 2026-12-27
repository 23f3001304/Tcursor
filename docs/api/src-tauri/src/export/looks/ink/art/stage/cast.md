# src-tauri/src/export/looks/ink/art/stage/cast.rs

Walks the parts of a stage for one moment and gathers the things to draw. It follows the same delays, copies and ways as the flat sheet (`part/due.md`).

## MOST

```rust
const MOST: usize = 1500;
```

Beyond this many things no more are added.

## Layers

```rust
struct Layers { deep: f32, step: f32, nth: f32 }
```

For a drawing from the shelf that stands in the room: how deep its parts are, and how much each stands out further than the one below, so that they do not flicker through each other.

## Cast

```rust
pub struct Cast { pub things: Vec<Thing>, pub seen: u64, layers: Option<Layers> }
```

## Cast::lowest

The lowest point of all things.

## Cast::all

```rust
pub fn all<'a>(&mut self, places: &Places<'a>, parts: &'a [Part], l: &Live<'a>, over: Over<'a>, on: &Place, alpha: f32)
```

Every part of a list with its copies. `on` leads from their place to the scene.

## Cast::alone

```rust
pub fn alone<'a>(&mut self, places: &Places<'a>, p: &'a Part, l: &Live<'a>, over: Over<'a>, on: &Place) -> f32
```

One body, and how much of it there is. Its skin stays opaque and the whole picture fades.

## Cast::one

```rust
fn one<'a>(&mut self, places: &Places<'a>, p: &'a Part, l: &Live<'a>, over: Over<'a>, on: &Place, alpha: f32, whole: bool) -> f32
```

One part: its way, its pose around `about` or its middle, and its depth `z`. A group or stage passes on to its parts. A picture whose asset is a drawing stands as bodies, a model as its own meshes, and everything else as the bodies of its kind. A part that grows is see-through only at the very begin, since a body one can look through looks like glass.

## Cast::note

Adds a picture from the shelf, and its frame, to `seen`.

## Cast::bodies

The meshes of one part with its skin.

## Cast::drawing

A drawing from the shelf as bodies in the part's box, with `deep` or 12% of the shorter side as its thickness.
