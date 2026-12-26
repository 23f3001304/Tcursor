# src-tauri/src/export/gpu/layer.rs

A frame-sized, premultiplied BGRA overlay (the words, or the pointer) that remembers which box of it is in use and counts its changes.

## Layer

```rust
pub struct Layer { /* px, w, h, rect, rev */ }
```

The pixel buffer is allocated on the first paint. `rect` is the painted box `[x0, y0, x1, y1]`, `rev` a change counter.

## Layer::new

```rust
pub fn new(w: u32, h: u32) -> Self
```

An empty layer of this size.

## Layer::rect

```rust
pub fn rect(&self) -> Option<[u32; 4]>
```

The painted box, or `None` when the layer is empty.

## Layer::rev

```rust
pub fn rev(&self) -> u64
```

Changes on every paint and every clear that removed something. The GPU engine uploads the layer only when it changes.

## Layer::px

```rust
pub fn px(&self) -> &[u8]
```

The raw pixels (empty before the first paint).

## Layer::clear

```rust
pub fn clear(&mut self)
```

Zeroes the painted box only.

## Layer::paint

```rust
pub fn paint(&mut self, f: impl FnOnce(&mut [u8], u32, u32) -> Option<[u32; 4]>)
```

Clears, then lets `f` draw and report the box it painted.

`f` must paint premultiplied "over", alpha included, and return a box holding everything it painted. Pixels outside the box are neither shown nor wiped before the next paint.

## Layer::blend_onto

```rust
pub fn blend_onto(&self, out: &mut [u8])
```

Blends the painted box over a BGRA frame of the same size (CPU engine).

## used

```rust
pub fn used(px: &[u8], w: u32, h: u32) -> Option<[u32; 4]>
```

The smallest box holding every pixel with non-zero alpha, or `None`.
