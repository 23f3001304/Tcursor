# src-tauri/src/export/looks/ink/art/stage/cast/mod.rs

Walks the parts of a stage for one moment and gathers the things to draw. It follows the same delays, copies and ways as the flat sheet (`part/due.md`). `body.rs` makes the bodies, `open.rs` cuts them, `apart.rs` moves them away from each other and `way.rs` lets them ride through space.

## Known

```rust
pub struct Known {
    pub place: Place,
    pub size: P3,
    pub things: Range<usize>,
    gone: Range<usize>,
}
```

Where a part of the drawing is: its middle, how large it is in the units there, its things, and what of it was cut away as a whole.

## MOST

```rust
const MOST: usize = 1500;
```

Beyond this many things no more are added.

## Cast

```rust
pub struct Cast {
    pub things: Vec<Thing>,
    pub tags: Vec<u64>,
    pub seen: u64,
    pub known: HashMap<u64, Known>,
    whole: Vec<Arc<Mesh>>,
    gone: Vec<(Arc<Mesh>, Place)>,
    opened: Vec<(usize, P3)>,
    layers: Option<Layers>,
    blade: Option<Blade>,
    tag: u64,
}
```

Everything that stands in a stage at one moment. `tags` has a number for each thing that stays the same from one moment to the next, so that a shutter finds it again.

## Cast::lowest

The lowest point of all things.

## Cast::cut

```rust
pub fn cut(&self) -> Vec<bool>
```

Which things are only what a cut has left or opened, so that their corners are others a moment later.

## Cast::find

```rust
pub fn find(&self, name: &str, i: usize) -> Option<&Known>
```

The part with a name. When that does not say which of its copies, it is the one asked for, or else the first that is there.

## Cast::stage

```rust
pub fn stage<'a>(
    &mut self,
    places: &Places<'a>,
    p: &'a Part,
    l: &Live<'a>,
    inner: Over<'a>,
    root: &Place,
    [_, _, w, h]: Frame,
)
```

All the parts of a stage, cut and moved apart as the stage itself says.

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
