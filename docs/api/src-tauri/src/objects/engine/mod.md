# src-tauri/src/objects/engine/mod.rs

The models themselves. This code runs only in the second program (`eyes`).

## open

```rust
pub fn open(folder: &Path, ask: &Ask) -> Result<Box<dyn Eyes>, String>
```

The eyes for this kind of object. It asks the card first (`card/mod.md`): without enough free memory it begins on the processor, which does the same work more slowly. When the card fails, the processor steps in (`sure.md`). The model is freed when the program ends, which is as soon as the job does.

## load

```rust
fn load(folder: &Path, ask: &Ask, on_card: bool) -> Result<Box<dyn Eyes>, String>
```

Loads ONNX Runtime and the model for this kind of object. The part for the graphics card is only loaded with `on_card`.

## planes

```rust
fn planes(rgb: &[u8], (pw, ph): (usize, usize), (w, h): (usize, usize), to: [usize; 4], each: impl Fn(usize, f32) -> f32 + Sync) -> Tensor
```

A picture as the models take it: one plane for each colour. It fills the box `to`, and its borders go on around it.

## NEED

```rust
const NEED: Need = Need
```

What a model takes on the graphics card, in MiB. Measured with the real models on Vulkan: 1700 to 2000 while a thing is followed. The rest is a margin. The model for people is much smaller and was not measured alone.
