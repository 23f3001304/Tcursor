# src-tauri/src/objects/engine/ort/table.rs

Places in the function table of ONNX Runtime and the types of the functions there, taken from its public header `onnxruntime_c_api.h`. The table only ever grows, so a place stays right in later versions.

## VERSION

```rust
pub const VERSION: u32 = 22
```

The version of the table that is asked for. Every place used here is in it.
