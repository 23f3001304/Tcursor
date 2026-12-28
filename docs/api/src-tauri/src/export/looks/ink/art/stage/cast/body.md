# src-tauri/src/export/looks/ink/art/stage/cast/body.rs

The bodies of one part: a drawing from the shelf, a model, or what its kind stands for.

## Layers

```rust
pub struct Layers {
    deep: f32,
    step: f32,
    nth: f32,
}
```

For a drawing from the shelf that stands in the room: how deep its parts are, and how much each stands out further than the one below, so that they do not flicker through each other.

## Layers::next

```rust
pub fn next(&mut self) -> f32
```

How far the next part stands out.

## Cast::bodies

```rust
pub fn bodies(
    &mut self,
    places: &Places,
    p: &Part,
    own: &Due,
    on: &Place,
    at: Frame,
    alpha: f32,
    t: f32,
) -> f32
```

Adds the bodies of a part and gives how deep it is.
