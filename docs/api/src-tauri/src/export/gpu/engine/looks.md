# src-tauri/src/export/gpu/engine/looks.rs

The GPU engine's part for looks: draw the recording's window as a picture of its own, hand it with the finished frame to the looks' chain, and keep the picture a change-over leaves.

## MOST

```rust
const MOST: u32 = 4096;
```

The largest long edge of the window's own picture.

## LookPass

```rust
pub struct LookPass { chain, camera, numbers, still, spare }
```

What the engine needs for looks only, made when the first one comes: the chain, a pipeline that draws the webcam by itself, a uniform block and planes for the window and stills, and a spare texture.

## window_dims

```rust
pub fn window_dims((w, h): (u32, u32), stills: usize) -> (u32, u32)
```

The size of the window's picture: twice the recording's size where that is within `MOST`, so a window that comes close stays as sharp as the flat one. With stills, or when that is too big, it is the recording's size, scaled down to fit `MOST`.

## only_window

```rust
pub fn only_window(scene: &Scene, (w, h): (u32, u32)) -> (Scene, Camera)
```

The same scene with nothing but the window, which fills the whole picture, and a camera that does not zoom.

## window_numbers

```rust
fn window_numbers(f: &FrameIn, dims: (u32, u32)) -> Uniforms
```

The uniforms for that scene, without webcam or looks.

## GpuEngine::look_pass

```rust
fn look_pass(&self) -> LookPass
```

Builds it.

## GpuEngine::with_looks

```rust
pub(super) fn with_looks(&mut self, enc: &mut CommandEncoder, f: &FrameIn, l: &LooksIn) -> usize
```

Draws a frame with looks, ends on frame 0 with the `after` effects run over it, and says which of the two frames holds the result.

## GpuEngine::hold_look

```rust
pub(super) fn hold_look(&mut self, f: &FrameIn, l: &LooksIn)
```

Draws the frame in a submission of its own and has the chain keep it.

## GpuEngine::looked

```rust
fn looked(&mut self, enc: &mut CommandEncoder, f: &FrameIn, l: &LooksIn, looks: &mut LookPass) -> Reg
```

The frame up to the end of the chain: stills, uploads, the window, the seas behind if the plan has any, the composite, the clip's own effects, then the chain with the webcam drawn as its own pass.

## GpuEngine::window

```rust
fn window(&self, enc: &mut CommandEncoder, l: &LooksIn, looks: &mut LookPass, dims: (u32, u32), u: &Uniforms)
```

The window as it is now, with the clip's own effects on it.

## GpuEngine::stills

```rust
fn stills(&mut self, f: &FrameIn, l: &LooksIn, looks: &mut LookPass, dims: (u32, u32))
```

Draws each still into its place in the window room, only when its key or the shown part changed. Each goes to the card in a submission of its own, because they share one set of numbers and one staging lane.
