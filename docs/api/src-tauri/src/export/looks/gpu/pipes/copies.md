# src-tauri/src/export/looks/gpu/pipes/copies.rs

The passes that copy, shrink and add up pictures.

## Pipes::add

```rust
pub fn add(&mut self) -> Option<Pipe>
```

Adds a picture to another one, as much of it as the blend constant says.

## Pipes::copy

```rust
pub fn copy(&mut self, fs: &'static str, to: TextureFormat) -> Option<Pipe>
```

A copy or shrink pass. `fs_soft` comes from the down shader, every other entry from the copy shader.
