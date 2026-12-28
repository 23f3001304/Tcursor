# src-tauri/src/export/looks/gpu/mod.rs

Runs a plan on the GPU: one pass after the other, each reading the picture the one before left.

## Sources

```rust
pub struct Sources<'a> { pub flat: &'a TextureView, pub wall: &'a TextureView, pub hand: Option<&'a TextureView> }
```

The pictures a frame starts from: the frame as composed without looks, the wallpaper and the pointer.

## Chain

```rust
pub struct Chain { .. }
```

The renderer's long-lived GPU state: pipelines, spare pictures, number buffers, the window picture, the letter atlas with its emoji and the frame kept for a change-over.

## Chain::begin

```rust
pub fn begin(&mut self)
```

Call once for every command encoder. The number buffers are written when the encoder is submitted, so two passes of one encoder must never share one.

## Chain::window

```rust
pub fn window(&mut self, dims: (u32, u32), stills: usize) -> &mut Window
```

The window as a picture of its own, with a layer for now and one for each still. It is made again only when the size differs by more than one percent or there are too few layers.

## Chain::window_done

```rust
pub fn window_done(&mut self, enc: &mut CommandEncoder, layer: usize)
```

Builds the smaller copies of a window layer after it was drawn.

## Chain::sea

```rust
pub fn sea(&mut self, enc: &mut CommandEncoder, all: &[Box<U>], wall: &TextureView) -> Option<Arc<TextureView>>
```

Draws the moving seas, which take the place of the wallpaper, one over the other on two pictures in turn. `None` when there is none.

## Chain::finish

```rust
pub fn finish(&mut self, enc: &mut CommandEncoder, last: Reg, to: &TextureView)
```

Copies the last picture into the frame's own format and takes the `Reg` back. The steps work with 16 bits and the frame has 8, so a fine noise of less than half a step is added here (`fs_last`): a large soft light would show rings without it. The noise is the same in every frame, and a picture that came in with 8 bits leaves as it was.

## Chain::keep

```rust
pub fn keep(&mut self, r: Reg)
```

Keeps the picture a change-over starts from. Steps with `two` set read it.

## Chain::run

```rust
pub fn run(&mut self, enc: &mut CommandEncoder, plan: &Plan, from: Sources, camera: &mut dyn FnMut(&mut CommandEncoder, &TextureView)) -> Reg
```

Runs the steps and returns the finished picture. The webcam step calls `camera`, which draws onto the current picture. When the plan has a `Join`, the picture from before the last `Scene` step is held for it. `inner` steps draw on a picture of their own, which `Keep` puts on the window. A step whose pipeline is missing is skipped.

## Chain::new

```rust
pub fn new(device: &Arc<wgpu::Device>, queue: &Arc<wgpu::Queue>, dims: (u32, u32)) -> Chain
```

The state for frames of `dims` pixels.

## Chain::main_without_window

```rust
fn main_without_window(&self, at: usize, hand: Option<&TextureView>) -> wgpu::BindGroup
```

The numbers and pictures of a pass that draws on the window's own picture, so that one is not bound.

## Chain::main_with

```rust
fn main_with(&self, at: usize, [wall, hand]: [&TextureView; 2], past: &TextureView) -> wgpu::BindGroup
```

The numbers and pictures every pass can read, with the ring of earlier pictures of this effect.
