# src-tauri/src/shelf/mod.rs

The shelf holds the pictures, moving pictures, drawings and 3D models that the user added for graphics. A part of a graphic names one by its id.

**Where it lies.** The user's own shelf is `<config dir>/TCursor/assets`. A project has its own `assets` folder with copies of what its graphics use, so it can be moved and sent as one (`brought.md`).

**One asset** is a folder named by its id:

- `asset.json`: the `Asset`.
- `picture.png` for a picture, `frames/0001.png` and up for a moving picture, `drawing.json` (an `Art`) for a drawing, with `source.svg` when it came from one.
- `model/` for a 3D model: `model.<ending>` and the files it names. Its `picture.png` is a portrait.
- `thumb.png`: a small picture. Drawings have none.
- `like/first.png` for a character or a model that TCursor made: the picture it all came from.

**Ids.** An id follows from the name and the content, so the same id means the same thing in every folder and a project's copy can stand in for the user's.

## add

Putting things on the shelf. See `add/mod.md`.

## brought

A project's copies. See `brought.md`.

## commands

The IPC commands. See `commands.md`.

## image

Pictures and shadows. See `image.md`.

## look

Looking an id up. See `look.md`.

## roots

The folders. See `roots.md`.

## solid

3D models. See `solid.md`.

## Kind

```rust
pub enum Kind { Picture, Moving, Drawing, Model }
```

`Moving` is pictures that follow one another, from a GIF or a short video. `Drawing` is parts that can be changed one by one, from an SVG or a kept graphic. `Model` is a 3D file: a character, a product or a scene.

## Asset

```rust
pub struct Asset { pub id: String, pub name: String, pub kind: Kind, pub size: [f32; 2], pub frames: u32, pub fps: f32, pub parts: Vec<String>, pub moves: Vec<String>, pub from: String, pub added_ms: u64, pub made: Option<Made> }
```

`size` is in pixels, or in the units of a drawing. `frames` and `fps` belong to a moving picture. `parts` are the ids in a drawing or the named parts of a model, and `moves` the movements a model brings. `from` is the name of the file it came from, empty for a kept graphic. `added_ms` is milliseconds since 1970. `made` says from which words TCursor made it, and is not written for anything else.

## ABOUT

`asset.json`. An asset counts as there only when this file is.

## PICTURE

`picture.png`.

## THUMB

`thumb.png`.

## FRAMES

`frames`.

## CLEAR

```rust
pub(crate) const CLEAR: &str = "png";
```

The ending of a frame with see-through parts.

## FULL

```rust
pub(crate) const FULL: &str = "jpg";
```

The ending of a frame without them: film, which would take ten times the room as PNG.

## DRAWING

`drawing.json`.

## MODEL

`model`, the folder and the file name of a 3D model.

## Asset::secs

How long a moving picture is, in seconds.

## LIKE

`like`, the folder of what a made asset came from.

## FIRST

`first.png`, the picture in it.
