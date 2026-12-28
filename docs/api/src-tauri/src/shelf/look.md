# src-tauri/src/shelf/look.rs

Looks an id up and remembers the answer, since every frame asks.

## Known

An asset with its folder and, for a drawing, its `Art`.

## KNOWN

What was found, by id. An id that was not found is not remembered, so it is found once it appears.

## read

```rust
pub(super) fn read(dir: &Path) -> Option<Asset>
```

The `asset.json` of a folder. Its id must be the folder's name.

## bundled

```rust
fn bundled(id: &str) -> Option<Known>
```

A photograph that comes with TCursor (`edit/art/ready/photos`). It has no folder, so a project never takes a copy of it.

## known

The asset of an id, from the cache or from the first folder that has it.

## asset

```rust
pub fn asset(id: &str) -> Option<Arc<Asset>>
```

What is kept under an id.

## drawing

```rust
pub fn drawing(id: &str) -> Option<Arc<Art>>
```

The drawing of an id, `None` for a picture.

## on_stage

A model in a stage with a floor, in its first movement, turning a little.

## begin

```rust
pub fn begin(id: &str) -> Option<Value>
```

A graphic to begin from, as `like` takes it: a drawing as it is, a model in a stage, or for a picture a sheet with one `picture` part that pops in.

## missing

```rust
pub fn missing(art: &Art) -> Vec<String>
```

The assets a graphic names that are in no folder.

## first

```rust
pub fn first(id: &str) -> Option<Vec<u8>>
```

The picture a made asset came from, so that the same character can be made again. `None` for others.

## shown

A file that shows an asset: the picture itself, the first frame of a film, or the small picture of a model. Nothing for one that comes with TCursor, which has no folder.

## dir

The folder of an id.

## forget

```rust
pub fn forget(id: &str)
```

Drops an id from the cache, after it was added, renamed or taken away.
