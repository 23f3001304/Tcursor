# src-tauri/src/export/looks/gpu/shapes/carry.rs

Takes the shapes along with every step that moves the window.

## Chain::carry

```rust
pub(in crate::export::looks::gpu) fn carry(&mut self, enc: &mut CommandEncoder, step: &Step, from: Sources, casts: &mut Casts)
```

Does to the shapes what a step has just done to the window: the scene, a card that is lifted off, a shape in space, one inside another, or the way from one place to the next.

## Chain::cast

```rust
fn cast(&mut self, enc: &mut CommandEncoder, s: &Step, from: Sources, sheet: &Reg) -> Option<Reg>
```

Draws the step's mesh with how much of the object is on it.
