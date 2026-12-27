# src-tauri/src/export/looks/gpu/passes.rs

Encodes one step of a plan: full picture effects with their dots, the redrawn scene, or a shape in space.

## Chain::step

```rust
pub(super) fn step(&mut self, enc: &mut CommandEncoder, s: &Step, from: Sources, last: &Reg, second: Option<&Reg>, to: &Reg) -> bool
```

Returns `false` when nothing was drawn, so the caller keeps the old picture. A step with its own code, or the text pass, also gets the smaller copies of its sheet. For a `two` step with a kept picture, the first input is that picture and the second is the current one.

## Chain::onto

```rust
pub(super) fn onto(&mut self, enc: &mut CommandEncoder, s: &Step, from: Sources, last: &Reg)
```

Lays the pointer over the window's own picture (`Hand`) or puts a finished shape in its place (`Keep`) and builds its smaller copies again. The window is not bound for it, because a pass cannot read the picture it draws on.

## Chain::shape

```rust
fn shape(&mut self, enc: &mut CommandEncoder, main: &wgpu::BindGroup, (name, stand, own, verts, count): (&str, Stand, Option<&Own>, u32, u32), [a, b]: [Option<&TextureView>; 2], to: &Reg) -> bool
```

Draws a shape in three parts: a small shadow picture first, then what lies behind the shape and the shape itself, with depth and four samples.
