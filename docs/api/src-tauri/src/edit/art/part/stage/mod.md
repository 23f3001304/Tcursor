# src-tauri/src/edit/art/part/stage/mod.rs

What only counts for a `stage`, the room with solid things in it, and for the solid things. In JSON all these keys lie in the part itself (`Part::solid` is flattened). The engine draws them in `export/looks/ink/art/stage`. The eye, the lamp and the floor are in `eye.md`, what single things do in `own.md`.

Places are in the units of the stage: x to the right and y down as on the sheet, z towards the viewer. Angles are in degrees.

## copy

```rust
pub fn copy(name: &str) -> (&str, Option<usize>)
```

`bar:3` is the third copy of the part `bar`, and gives 2. Without a number at its end the name is an id as it stands.

## Stuff

```rust
pub enum Stuff {
    Matte,
    Glossy,
    Metal,
    Glass,
    Glow,
    Clay,
    Screen,
    Paper,
    Rubber,
    Satin,
    Lacquer,
    Stone,
    Brushed,
}
```

What a thing is made of. Written in lower case. Without it a thing is matte (`export/looks/ink/art/stage/skin.md`).

`screen` is a sheet of glass that shines a little, so that what lies on it looks as on a device.

`paper`, `stone` and `brushed` (metal with fine lines) show a grain from close by. `rubber` is dull with a faint gleam, `satin` has a wide soft one, and `lacquer` is a colour under clear varnish.

## Body

```rust
pub enum Body {
    Cube,
    Ball,
    Capsule,
    Tube,
    Cone,
    Ring,
    Turned,
}
```

The shape of a `solid` part, under the key `shape`, `cube` by default. `turned` turns the part's `points`, each how far out and how high, around the upright axis.

## Solid

```rust
pub struct Solid {
    pub z: Option<Num>,
    pub deep: Option<Num>,
    pub stuff: Option<Stuff>,
    pub shape: Body,
    pub eye: Option<Eye>,
    pub lamp: Option<Lamp>,
    pub floor: Option<Floor>,
    pub act: String,
    pub joints: BTreeMap<String, Joint>,
    pub cut: Option<Cut>,
    pub shell: Option<Num>,
    pub apart: Option<Apart>,
    pub pin: Option<Pin>,
    pub stream: Option<Stream>,
    pub curl: Option<Num>,
    pub shutter: Option<Num>,
}
```

- `z`: the middle of the part towards the viewer.
- `deep`: how thick it is. Without it, a thickness that fits its kind.
- `act`: the name of a movement of a model.
- `joints`: by the name of a part of a model.

- `cut`: what is taken away so that one sees inside.
- `shell`: how thick the wall of a body is that is hollow where it is cut. Only counts for boxes, ovals and solids under a cut.
- `apart`: how far the parts of a group, a stage or a model are moved away from each other.
- `pin`: a flat part of the sheet that holds on to a spot in a stage.
- `stream`: the copies ride along `along` without end.
- `curl`: how far a picture is bent around its upright axis, -340 to 340 degrees.
- `shutter`: how much of a frame a stage is open for, 0 to 1. What is fast becomes soft.

## Bound

```rust
pub type Bound<'a> = (&'static str, &'a mut Option<Num>, f32, f32);
```

A number with its key and its range.

## Solid::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

Every `Num` here. `Part::numbers` adds them to its own, so they are tidied and checked. A new `Num` field must be listed here.
