# src-tauri/src/objects/engine/mod.rs

The models themselves. This code runs only in the second program (`eyes`).

## open

```rust
pub fn open(folder: &Path, ask: &Ask) -> Result<Box<dyn Eyes>, String>
```

Loads ONNX Runtime and the model for this kind of object.

## planes

```rust
fn planes(rgb: &[u8], (pw, ph): (usize, usize), (w, h): (usize, usize), to: [usize; 4], each: impl Fn(usize, f32) -> f32 + Sync) -> Tensor
```

A picture as the models take it: one plane for each colour. It fills the box `to`, and its borders go on around it.
