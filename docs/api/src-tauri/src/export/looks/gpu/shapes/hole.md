# src-tauri/src/export/looks/gpu/shapes/hole.rs

Takes an object out of a picture and closes the hole.

## Chain::around

```rust
fn around(&mut self, enc: &mut CommandEncoder, u: &U, pic: &TextureView, shape: &TextureView) -> Reg
```

Finds the colour that is around the object almost everywhere, as on a page, and what is left of the picture without the object.

## Chain::without

```rust
pub(in crate::export::looks::gpu) fn without(&mut self, enc: &mut CommandEncoder, u: &U, pic: &TextureView, shape: &TextureView) -> Reg
```

The picture without the object. A plain ground goes on where it was, and otherwise its surroundings run together there. What the webcam's panel covers is left alone.

## Chain::hollow

```rust
pub(in crate::export::looks::gpu) fn hollow(&mut self, enc: &mut CommandEncoder, plan: &Plan, nth: usize, casts: &Casts)
```

The same for the window's own picture, before everything but the object moves. `refill` puts it back.

## Chain::refill

```rust
pub(super) fn refill(&mut self, enc: &mut CommandEncoder)
```

The window's own picture as it was.
