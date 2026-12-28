# src-tauri/src/export/gpu/engine/looks.rs

The GPU engine's part for looks: draw the recording's window as a picture of its own, hand it with the finished frame to the looks' chain, and keep the picture a change-over leaves.

## LookPass

```rust
pub struct LookPass { chain, camera, numbers, face, still, spare }
```

What the engine needs for looks only, made when the first one comes: the chain, a pipeline that draws the webcam by itself, a uniform block each for the window and the webcam's own picture, planes for stills, and a spare texture.

## layers_of

```rust
fn layers_of(l: &LooksIn) -> usize
```

How many layers the window's picture has besides the window: the stills and the webcam.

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

## GpuEngine::face

```rust
fn face(&self, enc: &mut CommandEncoder, l: &LooksIn, looks: &mut LookPass, dims: (u32, u32), u: &Uniforms)
```

Puts the webcam's picture on the layer after the stills. It has its own numbers because it goes to the card in the same submission as the window.

## GpuEngine::stills

```rust
fn stills(&mut self, f: &FrameIn, l: &LooksIn, looks: &mut LookPass, dims: (u32, u32))
```

Draws each still into its place in the window room, only when its key or the shown part changed. Each goes to the card in a submission of its own, because they share one set of numbers and one staging lane.

## LookPass::forget_pasts

```rust
pub(super) fn forget_pasts(&mut self)
```

Hands the wish on to the chain.
