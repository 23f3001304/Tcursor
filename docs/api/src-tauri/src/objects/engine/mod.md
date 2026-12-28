# src-tauri/src/objects/engine/mod.rs

The models themselves. This code runs only in the second program (`eyes`).

## open

```rust
pub fn open(folder: &Path, ask: &Ask) -> Result<Box<dyn Eyes>, String>
```

Loads ONNX Runtime and the model for this kind of object. It asks the card first (`card/mod.md`): without enough free memory the part for the graphics card is not loaded, and the processor does the same work more slowly. The model is freed when the program ends, which is as soon as the job does.

## planes

```rust
fn planes(rgb: &[u8], (pw, ph): (usize, usize), (w, h): (usize, usize), to: [usize; 4], each: impl Fn(usize, f32) -> f32 + Sync) -> Tensor
```

A picture as the models take it: one plane for each colour. It fills the box `to`, and its borders go on around it.

## NEED

```rust
const NEED: Need = Need
```

What a model takes on the graphics card, in MiB. An estimate: it was not measured with the real models yet.
