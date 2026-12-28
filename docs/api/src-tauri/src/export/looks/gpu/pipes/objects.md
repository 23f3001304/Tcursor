# src-tauri/src/export/looks/gpu/pipes/objects.rs

The pipelines that have to do with objects.

## Pipes::only

```rust
pub fn only(&mut self, fs: &'static str, target: TextureFormat) -> Option<Pipe>
```

A pass of `only.wgsl` for this kind of target.

## Pipes::cast

```rust
pub fn cast(&mut self, name: &str, stand: Stand, own: Option<&Own>) -> Option<Pipe>
```

A shape in space, drawn with how much of an object is on every point instead of with its colours. It is the same mesh with the same numbers, so the object is exactly where the window shows it.
