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
pub enum Why { Look, Stands, Cut(f32), Moves(f32) }
```

Whether an effect changes the picture, words or a drawing stand on it, one clip changes into the next, or the window moves.

## Part

```rust
pub struct Part { pub nth: usize, pub thing: usize, pub rest: bool, pub of: Of }
```

One shape of the plan's list, which side of it, and the first shape of the same object, which is the same for every edge it is asked for with.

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

Draws something for one object, or for everything but it: the picture is put aside, the look is drawn, and both are mixed. What changes everything but the object gets a picture without it (`Out`). Nothing is left behind when the look has drawn nothing.

## Draft::each

```rust
pub fn each(&mut self, looks: &[&Told], why: Why, draw: impl Fn(&mut Draft, &[&Told]))
```

The same for several looks one after the other. Those that are for the same object are drawn as one.

## Draft::panelled

```rust
fn panelled(&mut self, p: Part)
```

Tells a step where the webcam's panel lies, because what it covers of an object on the window cannot be seen, and where a hole has to end: with the window for an object on it, with the panel for somebody in the webcam. Once the object itself or the window without it has moved, that place is not known any more, and its holes end nowhere.
