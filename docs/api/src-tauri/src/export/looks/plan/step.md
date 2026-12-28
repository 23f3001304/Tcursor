# src-tauri/src/export/looks/plan/step.rs

What a plan consists of.

## Draw

```rust
pub enum Draw { Scene, Join, Camera, Hand, Keep, Aside { out: Out, }, Only { nth: usize, rest: bool, why: Why, }, Fx { fx: &'static str, dabs: &'static str, many: u32, }, Mesh { mesh: &'static str, verts: u32, count: u32, } }
```

What a step draws. `Aside` keeps the picture as it is now, `Only` mixes it with what was drawn since, inside or outside of an object.

## Step

```rust
pub struct Step { pub draw: Draw, pub u: Box<U>, pub ink: Option<Ink>, pub own: Option<Arc<Own>>, pub two: bool, pub inner: bool, pub pen: bool, pub moves: bool, pub keeps: Keeps }
```

One pass with its numbers. `moves` says that it takes a part off the window, so shapes have to go along. `keeps` is what a written effect hands on from part to part and from picture to picture (`made/time/memory.md`).

## Step::shapes

```rust
pub fn shapes(&self) -> bool
```

Whether it draws shapes in space.

## Out

```rust
pub enum Out { Nothing, OfWindow(usize), OfPicture(usize) }
```

What is taken out between the two. A blur around an object would draw the object's colours far beyond its edge, so it is drawn on a picture without the object.
