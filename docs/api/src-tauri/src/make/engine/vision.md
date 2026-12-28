# src-tauri/src/make/engine/vision.rs

BiRefNet lite through `vision-cli` of vision.cpp (v0.3.0): cuts a thing out of any picture.

## Vision

```rust
pub struct Vision
```

The program and its weights.

## Vision::new

```rust
pub fn new(folder: &Path) -> Option<Self>
```

`None` when one of the two is not there.

## NEED

```rust
const NEED: Need
```

What it takes of the graphics card. With less free it works on the processor, which takes a few seconds longer.

## Vision::cut

```rust
pub fn cut(&self, png: &[u8], room: &Path, w: &Watch) -> Result<Pixels, String>
```

The thing alone, with clean colours at its edges.
