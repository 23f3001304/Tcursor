# src-tauri/src/export/looks/gpu/shapes/part.rs

Keeps what was just drawn inside an object, or outside of it.

## Chain::part

```rust
pub(in crate::export::looks::gpu) fn part(&mut self, enc: &mut CommandEncoder, plan: &Plan, step: &Step, last: &mut Arc<Reg>, (before, were): (Arc<Reg>, Vec<Place>), casts: &mut Casts)
```

Mixes the picture before and after with the shape. When the window has moved for one object only, the object throws a soft shadow and its old place is closed. When everything else has moved, the object stays where it was.
