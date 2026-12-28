# src-tauri/src/edit/art/part/stage/eye.rs

The eye that looks at a stage, its light and its floor.

## Eye

```rust
pub struct Eye {
    pub turn: Option<Num>,
    pub tip: Option<Num>,
    pub roll: Option<Num>,
    pub zoom: Option<Num>,
    pub near: Option<Num>,
    pub x: Option<Num>,
    pub y: Option<Num>,
    pub z: Option<Num>,
    pub on: String,
    pub focus: Option<Num>,
    pub sharp: String,
    pub far: Option<Num>,
    pub views: Vec<Look>,
    pub drift: Option<Num>,
}
```

Where a stage is looked at from. `turn` goes around it and `tip` over it. `zoom` is 0.05 to 50. `near` is how strong the perspective is, 0 to 1. `x`, `y`, `z` is the point looked at, by default the middle of the stage's box, or counted from the middle of the part `on`.

- `focus`, 0 to 1: how soft everything gets that is nearer or further than what is sharp. Sharp is what the eye looks at, or the part `sharp`, and `far` units behind it.
- `views`: where the eye goes, one after the other. The other keys are where it is before the first one.
- `drift`, 0 to 1: how much it moves by itself. Half with `views` and none without.

## Eye::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

Every `Num` of the eye and its views, with its range.

## Eye::tidy

```rust
pub fn tidy(&mut self)
```

Puts the views in the order of their times, at most 24 of them.

## Look

```rust
pub struct Look {
    pub at: f32,
    pub secs: f32,
    pub ease: Ease,
    pub on: String,
    pub size: Option<Num>,
    pub turn: Option<Num>,
    pub tip: Option<Num>,
    pub roll: Option<Num>,
    pub zoom: Option<Num>,
    pub near: Option<Num>,
    pub x: Option<Num>,
    pub y: Option<Num>,
    pub z: Option<Num>,
}
```

One view. The eye sets off at second `at` and is there `secs` later (1.4). `on` is the id of what it looks at, `bar:3` for the third copy of `bar`, and `size` how much of the stage that fills (0.55). What is missing stays as it was in the view before, also when there is no such copy. The first view is there from the start.

## Look::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

Every `Num` of a view, with its range.

## Lamp

```rust
pub struct Lamp {
    pub turn: Option<Num>,
    pub up: Option<Num>,
    pub strength: Option<Num>,
    pub warm: Option<Num>,
    pub soft: Option<Num>,
    pub rim: Option<Num>,
    pub shade: Option<Num>,
}
```

The light. `turn` and `up` (-90 to 90) say where it comes from, `strength` is 0 to 4, `warm` -1 (cold) to 1, `soft` 0 (hard shadows) to 1, `rim` (bright edges) 0 to 3, `shade` (dark shadows) 0 to 1.

## Lamp::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

Every `Num` of the lamp, with its range.

## Floor

```rust
pub struct Floor {
    pub y: Option<Num>,
    pub alpha: Option<Num>,
    pub fill: String,
    pub mirror: Option<Num>,
}
```

The floor that shadows fall on. Without `y` it lies under the lowest thing. A stage without `floor` has none. `alpha` is 0 to 1.

With a `fill`, a colour, the things stand in a studio: a floor of this colour that goes over into the wall, under a large lamp that is close and stands still in the room. `mirror` is how clearly they are seen in it, 0 to 1. When the stage fills its sheet and the drawing has a `behind` that hides everything, the floor covers the page. With `clip` it ends sharply at its box, otherwise it fades around it.

## Floor::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

Every `Num` of the floor, with its range.
