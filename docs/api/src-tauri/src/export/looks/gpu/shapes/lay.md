# src-tauri/src/export/looks/gpu/shapes/lay.rs

Brings the shapes to the graphics card and lays them where they belong.

## Chain::found

```rust
fn found(&mut self, enc: &mut CommandEncoder, (key, size, px): &Points) -> usize
```

The place of a shape among those that are kept. A new one takes the texture of the oldest.

## Chain::lay

```rust
fn lay(&mut self, enc: &mut CommandEncoder, lay: &Lay, to: Onto)
```

Draws one shape, soft, larger or smaller as it was asked for.

## Chain::laid

```rust
fn laid(&mut self, enc: &mut CommandEncoder, lay: &Lay) -> Option<Reg>
```

A shape on a sheet over the window's picture, with smaller copies, so that it stays smooth when the window gets small.

## Chain::casts

```rust
pub(in crate::export::looks::gpu) fn casts(&mut self, enc: &mut CommandEncoder, plan: &Plan, lays: &[Option<Lay>]) -> Casts
```

All shapes of a frame, on the window and where that lies flat in the finished picture.

## Chain::faces

```rust
pub(in crate::export::looks::gpu) fn faces(&mut self, enc: &mut CommandEncoder, lays: &[Option<Lay>], casts: &mut Casts)
```

Shapes in the webcam, once the webcam is on the picture.

## Chain::cut_outs

```rust
pub(in crate::export::looks::gpu) fn cut_outs(&mut self, enc: &mut CommandEncoder, plan: &Plan, lays: &[Option<Lay>])
```

Objects that drawings show with nothing around them: each becomes a picture with an opening, in a layer behind the others.
