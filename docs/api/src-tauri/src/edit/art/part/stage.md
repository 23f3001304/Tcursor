# src-tauri/src/edit/art/part/stage.rs

What only counts for a `stage`, the room with solid things in it, and for the solid things. In JSON all these keys lie in the part itself (`Part::solid` is flattened). The engine draws them in `export/looks/ink/art/stage`.

Places are in the units of the stage: x to the right and y down as on the sheet, z towards the viewer. Angles are in degrees.

## Stuff

```rust
pub enum Stuff { Matte, Glossy, Metal, Glass, Glow, Clay }
```

What a thing is made of. Written in lower case. Without it a thing is matte (`export/looks/ink/art/stage/skin.md`).

## Body

```rust
pub enum Body { Cube, Ball, Capsule, Tube, Cone, Ring, Turned }
```

The shape of a `solid` part, under the key `shape`, `cube` by default. `turned` turns the part's `points`, each how far out and how high, around the upright axis.

## Eye

```rust
pub struct Eye { pub turn: Option<Num>, pub tip: Option<Num>, pub roll: Option<Num>, pub zoom: Option<Num>, pub near: Option<Num>, pub x: Option<Num>, pub y: Option<Num>, pub z: Option<Num> }
```

Where a stage is looked at from. `turn` goes around it and `tip` over it. `zoom` is 0.05 to 50. `near` is how strong the perspective is, 0 to 1. `x`, `y`, `z` is the point looked at, by default the middle of the stage's box.

## Lamp

```rust
pub struct Lamp { pub turn: Option<Num>, pub up: Option<Num>, pub strength: Option<Num>, pub warm: Option<Num>, pub soft: Option<Num>, pub rim: Option<Num>, pub shade: Option<Num> }
```

The light. `turn` and `up` (-90 to 90) say where it comes from, `strength` is 0 to 4, `warm` -1 (cold) to 1, `soft` 0 (hard shadows) to 1, `rim` (bright edges) 0 to 3, `shade` (dark shadows) 0 to 1.

## Floor

```rust
pub struct Floor { pub y: Option<Num>, pub alpha: Option<Num> }
```

The floor that shadows fall on. Without `y` it lies under the lowest thing. A stage without `floor` has none. `alpha` is 0 to 1.

## Joint

```rust
pub struct Joint { pub x: Option<Num>, pub y: Option<Num>, pub z: Option<Num>, pub turn: Option<Num>, pub tip: Option<Num>, pub flip: Option<Num>, pub scale: Option<Num> }
```

How one part of a model is moved out of its place, around its own middle. `scale` is 0 to 100.

## Solid

```rust
pub struct Solid { pub z: Option<Num>, pub deep: Option<Num>, pub stuff: Option<Stuff>, pub shape: Body, pub eye: Option<Eye>, pub lamp: Option<Lamp>, pub floor: Option<Floor>, pub act: String, pub joints: BTreeMap<String, Joint> }
```

- `z`: the middle of the part towards the viewer.
- `deep`: how thick it is. Without it, a thickness that fits its kind.
- `act`: the name of a movement of a model.
- `joints`: by the name of a part of a model.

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
