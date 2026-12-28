# src-tauri/src/edit/ops/looks/sides.rs

What a look is for: everything, one object, or everything but it.

## known

```rust
pub fn known(doc: &EditDoc, mut with: LookChange) -> LookChange
```

Leaves out `only` when it names an object the project does not have.

## together

```rust
pub fn together(looks: &mut [Look], id: &str)
```

Gives every graphic that goes on into this one, or that this one goes on into (`export/looks/plan/near.md`), the same `only`, also over several graphics. Otherwise a part that is carried over would jump from behind the object to the front on the frame where the two meet.
