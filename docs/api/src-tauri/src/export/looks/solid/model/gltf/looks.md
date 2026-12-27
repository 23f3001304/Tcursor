# src-tauri/src/export/looks/solid/model/gltf/looks.rs

The materials of a glTF file.

## skins

```rust
pub fn skins(file: &File, more: More, decode: Decode) -> Vec<Skin>
```

One `Skin` for each material. A picture that cannot be read is left out, the rest of the material stays.
