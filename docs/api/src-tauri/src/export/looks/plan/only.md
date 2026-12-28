# src-tauri/src/export/looks/plan/only.rs

For whom the looks of a frame are: which shapes it needs, and which of its passes belong to one object.

## Shape

```rust
pub struct Shape { pub object: String, pub of: Of, pub soft: f32, pub grow: f32, pub reach: f32 }
```

A shape with the softness and size a look wants. Looks that want the same one share it. With `reach` it is not the object but what is around it, getting weaker with the distance.

## Known

```rust
pub struct Known { pub object: Object, pub around: [f32; 4] }
```

An object with the box that holds it at every moment.

## Why

```rust
pub enum Why { Look, Cut(f32), Moves(f32) }
```

Whether something was drawn over it, one clip changes into the next, or the window moves.

## Part

```rust
pub struct Part { pub nth: usize, pub rest: bool, pub of: Of }
```

One shape of the plan's list, and which side of it.

## shapes

```rust
pub fn shapes(told: &mut Vec<Told>, known: &[Known]) -> Vec<Shape>
```

Finds the shapes that the looks ask for. The webcam does not move with the window. So a look that would move only somebody in it is left out, and one that moves everything but them is a plain one.

## Moment::cut_out

```rust
pub(super) fn cut_out(&self, (film, object): (Film, String)) -> Option<CutOut>
```

An object a drawing wants, if it is in the picture it is cut out of. The box around it is worked out for the part of the recording that is on show.

## cut_outs

```rust
pub fn cut_outs(told: &mut [Told]) -> Vec<CutOut>
```

Gives every cut-out of a frame its layer behind the pictures. Two drawings with the same one share it.

## Draft::only

```rust
pub fn only(&mut self, part: Option<Part>, why: Why, draw: impl FnOnce(&mut Draft))
```

Draws something for one object, or for everything but it: the picture is put aside, the look is drawn, and both are mixed. Nothing is left behind when the look has drawn nothing.

## Draft::each

```rust
pub fn each(&mut self, looks: &[&Told], draw: impl Fn(&mut Draft, &[&Told]))
```

The same for several looks one after the other. Those that are for the same object are drawn as one.
