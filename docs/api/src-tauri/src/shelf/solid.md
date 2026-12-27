# src-tauri/src/shelf/solid.rs

3D models of the shelf: reading them, their portrait, and keeping them while they are in use.

## Figure

```rust
pub struct Figure { pub model: Model, pub fitted: Place, pub size: [f32; 2] }
```

A model, the place that makes it one unit high around its middle, and its width and height then.

## decoded

A picture inside of a model that is no PNG, through ffmpeg, at most 2048 pixels on a side.

## figure

```rust
pub fn figure(bytes: &[u8], name: &str, more: &dyn Fn(&str) -> Option<Vec<u8>>) -> Result<Figure, String>
```

Reads a model. `name` tells the format, and `more` gives the files it names.

## portrait

```rust
pub fn portrait(f: &Figure, side: usize) -> Image
```

A square picture of the model from the front and a little from the side, on a floor, in its first movement.

## MOST

```rust
const MOST: usize = 8;
```

The most models kept in memory. The least recently used goes first.

## Known

Models by id. One that could not be read is kept as `None`, so it is not tried again every frame.

## KNOWN

That list.

## opened

Reads the model of an id from its `model` folder: the file there called `model` with one of the endings of `SOLID`. What lies beside it may have the same name, as in `model.obj` and `model.mtl`.

## model

```rust
pub fn model(id: &str) -> Option<Arc<Figure>>
```

The model of an id, `None` for other assets.

## forget

Drops an id, when the asset changed.

## save

```rust
pub(super) fn save(of: &Image, to: &Path) -> Result<(), String>
```

Writes an `Image` as a PNG, with the opacity taken out of the colours.
