# src-tauri/src/export/looks/solid/model/obj.rs

The `.obj` file and its `.mtl` file. Each `o` or `g` name becomes a part.

## read

```rust
pub fn read(bytes: &[u8], more: More, decode: Decode) -> Result<Model, String>
```

Reads the file. Faces with more than three corners are cut into triangles, numbers below zero count from the end.
