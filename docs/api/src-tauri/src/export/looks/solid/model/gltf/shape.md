# src-tauri/src/export/looks/solid/model/gltf/shape.rs

The bodies of a glTF file and how bones pull at them.

## bodies

```rust
pub fn bodies(
    file: &File,
    from: &[usize],
    of: &[Option<usize>],
    skins: &[Skin],
) -> Result<Vec<Body>, String>
```

The bodies of all parts. `from` is the node of each part and `of` the part of each node.
