# src-tauri/src/export/looks/ink/art/stage/mod.rs

Solid things in a room. The things of a stage are built as meshes, drawn by the renderer of `export/looks/solid` into one picture for the frame, and that picture is laid on the sheet like any other. A `solid` part or a model on a flat sheet is drawn the same way, alone, in a room of its own.

## body

The meshes of a part. See `body/mod.md`.

## cast

Everything that stands in a stage. See `cast/mod.md`.

## ROOM

```rust
const ROOM: f32 = 0.14;
```

How far things and shadows may reach out of a stage's box, in parts of its shorter side. A stage with `clip` has no such room.

## ALONE

```rust
const ALONE: f32 = 0.34;
```

The same for a thing that stands alone, in parts of the longer side of its box.

## model

```rust
pub fn model(p: &Part) -> bool
```

Whether a part is a picture whose asset is a 3D model.

## alone

```rust
pub fn alone(p: &Part) -> bool
```

A body that lies on a sheet and not in a stage: a `solid` part or a model.

## solid

```rust
pub fn solid(p: &Part) -> bool
```

What is drawn as a picture of a room, which is slow: a stage, or a body that stands alone.

## shown

Draws the scene, or takes it from the kept pictures, and lays it on the sheet. Nothing happens without things, nor when nothing of the box lies on the page.

## stage

```rust
pub fn stage<'a>(
    pen: &mut Pen,
    p: &'a Part,
    l: &Live<'a>,
    at: Frame,
    inner: Over<'a>,
    places: &Places<'a>,
) -> Option<Held>
```

A `stage` part. Its parts count from the corner of its box.

Gives what stands in it, for the labels that hold on to that. A page that only scouts gets a note of what can be seen of the box, and no picture.

## single

```rust
pub fn single<'a>(pen: &mut Pen, p: &'a Part, l: &Live<'a>, over: Over<'a>, places: &Places<'a>)
```

A body without a stage. A `solid` is seen a little from the side and from above, a model from the front and a little from above. It fades as one picture.
