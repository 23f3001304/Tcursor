# src-tauri/src/export/looks/solid/draw/soft/mod.rs

The shallow focus of a lens. What is far away, what is sharp and what is near are drawn one by one, each without what stands before it, so that nothing of one gets into another and no edge has a halo. Where a body goes on from one slice to the next, the soft part ends and fades. There the picture is made as opaque as the scene is around that place, so that one does not see through the body. The floor and the wall of a studio have no edge of their own and get as soft as what stands around them. What shines in one slice lights up the air only as far as nothing in a nearer slice hides it.

## light

```rust
pub fn light(p: &[u8]) -> [f32; 4]
```

A pixel as light.

## picture

```rust
pub fn picture(set: &Set, lists: &[Vec<Id>], f: &Focus) -> Layer
```

The scene with everything soft that lies nearer or further than what the eye looks at. At most 3.6% of the shorter side.
