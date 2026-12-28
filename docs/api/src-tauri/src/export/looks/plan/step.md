# src-tauri/src/export/looks/plan/step.rs

What a plan consists of.

## Draw

```rust
pub enum Draw { Scene, Join, Camera, Hand, Keep, Aside { hollow: Option<usize>, }, Only { nth: usize, rest: bool, why: Why, }, Fx { fx: &'static str, dabs: &'static str, many: u32, }, Mesh { mesh: &'static str, verts: u32, count: u32, } }
```

What a step draws. `Aside` keeps the picture as it is now, `Only` mixes it with what was drawn since, inside or outside of an object.

## Step

```rust
pub struct Step { pub draw: Draw, pub u: Box<U>, pub ink: Option<Ink>, pub own: Option<Arc<Own>>, pub two: bool, pub inner: bool, pub pen: bool, pub moves: bool }
```

One pass with its numbers. `moves` says that it takes a part off the window, so shapes have to go along.

## Step::shapes

```rust
pub fn shapes(&self) -> bool
```

Whether it draws shapes in space.
