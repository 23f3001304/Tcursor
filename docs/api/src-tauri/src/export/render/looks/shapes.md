# src-tauri/src/export/render/looks/shapes.rs

Finds the shape of every object a frame asks for.

## Shapes

```rust
pub struct Shapes { pub folder: PathBuf, pub all_ms: u32, known: Vec<Known>, open: HashMap<u64, Option<Open>> }
```

The objects of the project with their films. A film stays open, and the last few pictures of it are kept, so playing costs one small unpacking for each new picture.

## Shapes::new

```rust
pub fn new(paths: &ProjectPaths, all_ms: u32, objects: Vec<Object>) -> Shapes
```

For a project.

## Shapes::change

```rust
pub fn change(&mut self, objects: Vec<Object>)
```

After an edit. Films that are open stay open, and one that was missing is looked for again.

## Shapes::known

```rust
pub fn known(&self) -> &[Known]
```

The objects with the box around each.

## Shapes::open

```rust
fn open(&mut self, o: &Object) -> &mut Option<Open>
```

The film of an object, opened once.

## Shapes::at

```rust
pub fn at(&mut self, id: &str, ms: u32) -> Option<ShapeIn>
```

The shape of an object at a moment of the recording. None when it is not there, or when its shape was not found yet. A box is there even without a film.

## Open

```rust
struct Open { film: ShapeFilm, last: Vec<(usize, Option<Form>)> }
```

A film that is in use.

## Open::at

```rust
fn at(&mut self, key: u64, ms: u32) -> Option<Form>
```

The picture that is shown at a moment.

## there

```rust
fn there(o: &Object, ms: u32, all_ms: u32) -> f32
```

How much of an object there is: it comes and goes within 200 ms at the ends of its time, but not at the ends of the recording.

## FrameRenderer::shapes_of

```rust
pub(super) fn shapes_of(&mut self, wanted: &[Shape], film: Option<u32>) -> Vec<Option<ShapeIn>>
```

The shapes a plan asks for. `film` is the moment of the recording. In a scene there is none, and no object.

## FrameRenderer::cuts_of

```rust
pub(super) fn cuts_of(&mut self, wanted: &[CutOut], film: Option<u32>) -> Vec<Option<ShapeIn>>
```

The shapes of the objects its drawings cut out. A drawing that shows an earlier moment gets the object as it was then, also in a scene.

## Shapes::renew

```rust
pub fn renew(&mut self)
```

Looks again for shapes that were not there. One that is found while the project is open is on show from the next picture on.
