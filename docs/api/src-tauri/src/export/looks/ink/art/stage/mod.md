# src-tauri/src/export/looks/ink/art/stage/mod.rs

Solid things in a room. The things of a stage are built as meshes, drawn by the renderer of `export/looks/solid` into one picture for the frame, and that picture is laid on the sheet like any other. A `solid` part or a model on a flat sheet is drawn the same way, alone, in a room of its own.

## body

The meshes of a part. See `body/mod.md`.

## cast

Everything that stands in a stage. See `cast.md`.

## name

The number a picture is kept under. See `name.md`.

## skin

What things are made of. See `skin.md`.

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

## MOST

```rust
const MOST: f32 = 2.4e6;
```

The most pixels of one picture, so that it can be drawn for every frame.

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

## View

The box that is looked at, the room around it, the corner the places count from, and the eye.

## View::whole

The box with its room. The picture covers this.

## View::root

From sheet units with y down to the units of the scene with y up. The shorter side of the whole box is 1, and its middle the middle of the box.

## eye

The eye of a part over the usual one. The point looked at is the middle of the box unless `x`, `y` or `z` say another.

## lamp

The light of a part over the usual one.

## floor

The floor, when the part has one. Without `y` it is under the lowest thing.

## pixels

As many pixels as the box takes on the page, at most `SHARP` on a side and `MOST` in all. A page that is drawn twice for one frame gets the same size both times.

## shown

Draws the scene, or takes it from the kept pictures, and lays it on the sheet. Nothing happens without things.

## stage

```rust
pub fn stage<'a>(pen: &mut Pen, p: &'a Part, l: &Live<'a>, at: Frame, inner: Over<'a>, places: &Places<'a>)
```

A `stage` part. Its parts count from the corner of its box.

## single

```rust
pub fn single<'a>(pen: &mut Pen, p: &'a Part, l: &Live<'a>, over: Over<'a>, places: &Places<'a>)
```

A body without a stage. A `solid` is seen a little from the side and from above, a model from the front and a little from above. It fades as one picture.
