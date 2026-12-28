# src-tauri/src/edit/object.rs

Objects of a recording: a card, a button, a mug, the person in the webcam. They have a name, so that an effect can be for one of them alone or for everything but it. Their shape over time is not in the project file but in a small film next to it (`objects/film/mod.md`).

In the project:

```json
"objects": [
  {"id": "o1", "name": "Chart", "of": "screen", "kind": "box", "at_ms": 0, "rect": [0.24, 0.21, 0.72, 0.62], "round": 33, "start_ms": 0, "end_ms": 24000},
  {"id": "o2", "name": "Me", "of": "cam", "kind": "person", "at_ms": 0, "start_ms": 0, "end_ms": 24000}
]
```

An effect names one with `"only": {"object": "o1", "rest": true}`.

## Of

```rust
pub enum Of { Screen, Cam }
```

The picture it is in.

## Kind

```rust
pub enum Kind { Box, Thing, Person }
```

- `Box` - *a place with round corners, drawn by hand. It needs no model, and it is followed when the page scrolls.*
- `Thing` - *found by a model from points, a box or words.*
- `Person` - *whoever is in front of the camera. A model finds them by itself.*

## Object

```rust
pub struct Object { pub id: String, pub name: String, pub of: Of, pub kind: Kind, pub at_ms: u32, pub rect: Option<[f32; 4]>, pub points: Vec<[f32; 3]>, pub say: Option<String>, pub round: f32, pub start_ms: u32, pub end_ms: u32 }
```

Places are shares of its picture, times are on the recording's own clock, so cuts and speed changes do not matter to it. `points` are x, y and whether the place belongs to the object (1) or not (0). `round` is the corner of a box, in pixels of a picture 1080 high.

## Object::tidy

```rust
pub fn tidy(mut self, all_ms: u32) -> Object
```

Brings every value into its range. `all_ms` is the length of the recording.

## Object::told

```rust
pub fn told(&self) -> bool
```

Whether there is enough to look for it: a box needs its place, a thing a point, a box or words.

## within

```rust
fn within(v: f32, lo: f32, hi: f32) -> f32
```

A number between two limits. One that is no number becomes the lower limit, or 0 when that is below 0.

## Only

```rust
pub struct Only { pub object: String, pub rest: bool, pub soft: f32, pub grow: f32, pub reach: f32 }
```

For whom an effect is. Lengths are in pixels of a picture 1080 high.

- `rest` - *for everything but the object.*
- `soft` - *how wide the change from one side to the other is.*
- `grow` - *how far the shape reaches over the edge of the object. Below 0 it stays inside.*
- `reach` - *with `rest`: how far from the object the effect goes, getting weaker on the way, as for a glow around a card. 0 is everywhere. Effects that move the window do not know it.*

Fields with their usual value are not written.

## Only::tidy

```rust
pub fn tidy(mut self) -> Only
```

Brings every value into its range.
