# src-tauri/src/export/looks/solid/draw/soft/mod.rs

The shallow focus of a lens. What is far away, what is sharp and what is near are drawn one by one, each without what stands before it, so that nothing of one gets into another and no edge has a halo. Where a surface goes on from one slice to the next, each fills its own part of a pixel, and their opacities are added and not laid over each other.

## picture

```rust
pub fn picture(set: &Set, lists: &[Vec<Id>], f: &Focus) -> Layer
```

The scene with everything soft that lies nearer or further than what the eye looks at. At most 3.6% of the shorter side.
