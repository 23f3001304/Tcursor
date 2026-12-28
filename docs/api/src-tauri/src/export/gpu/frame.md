# src-tauri/src/export/gpu/frame.rs

The contract between `FrameRenderer` and the two compositing engines: what goes into one frame, what comes out, and which engine is used.

## Nv12

```rust
pub struct Nv12<'a> { pub px: &'a [u8], pub w: u32, pub h: u32, pub matrix: Matrix }
```

A decoded nv12 picture (`w * h * 3 / 2` bytes) and the colour matrix that converts it to RGB.

## Outgoing

```rust
pub struct Outgoing<'a> { pub px: &'a [u8], pub shown: RectF, pub live: f32 }
```

A picture that is fading out under the live screen: an earlier clip or layout span. `px` is nv12 at the screen's size, `shown` the part of it the panel shows, `live` the weight of the live picture over it (0..1).

## Still

```rust
pub struct Still { pub key: (u32, u64), pub px: Arc<Vec<u8>> }
```

A moment of the recording that a look shows beside the live window. `key` changes with the pixels.

## LooksIn

```rust
pub struct LooksIn<'a> { pub plan: &'a Plan, pub on_window: &'a [FxState], pub after: &'a [FxState], pub stills: &'a [Still], pub shapes: &'a [Option<ShapeIn>], pub cuts: &'a [Option<ShapeIn>] }
```

What a frame with looks adds: the plan, the clip's own effects placed on the window's picture, what lies over everything (the grade), the stills, and the shapes of the objects that the plan and its cut-outs ask for.

## FrameIn

```rust
pub struct FrameIn<'a> {
    pub screen: Nv12<'a>,
    pub clip: Option<Outgoing<'a>>,
    pub span: Option<Outgoing<'a>>,
    pub webcam: Option<Nv12<'a>>,
    pub cam: Camera,
    pub bg: &'a [u8],
    pub bg_rev: u64,
    pub scene: &'a Scene,
    pub light: [f32; 2],
    pub fx: &'a [FxState],
    pub layers: [&'a Layer; 2],
    pub looks: Option<LooksIn<'a>>,
}
```

Everything one output frame is made of. `clip` is the outgoing clip of a clip dissolve and `span` the outgoing picture of a display switch. `bg` is BGRA at the output size; `bg_rev` changes whenever `bg` does, so an engine uploads it only then. `light` is how bright the recording and the webcam are, 1 as recorded. `fx` are effect passes in order. `layers` are drawn last: the words, then the pointer.

## Pixels

```rust
pub enum Pixels { Bgra, Nv12 }
```

The byte layout asked of a finished frame.

## Pixels::bytes

```rust
pub fn bytes(self, w: u32, h: u32) -> usize
```

Buffer size of a `w x h` picture: 4 bytes a pixel for `Bgra`, 3/2 for `Nv12`.

## Rendered

```rust
pub enum Rendered { Ready(Vec<u8>), Gpu(Pending) }
```

A finished frame: bytes in memory, or a GPU readback still on its way (`engine/readback.md`).

## Rendered::read

```rust
pub fn read<T>(self, f: impl FnOnce(&[u8]) -> T) -> anyhow::Result<T>
```

Gives `f` the frame's bytes, waiting for the GPU if needed. Errors if the card dropped the frame.

## Rendered::into_vec

```rust
pub fn into_vec(self) -> anyhow::Result<Vec<u8>>
```

The frame as an owned buffer; copies only for a GPU frame.

## FrameEngine

```rust
pub trait FrameEngine: Send {
    fn render(&mut self, f: &FrameIn, want: Pixels) -> anyhow::Result<Rendered>;
    fn hold(&mut self, _f: &FrameIn) -> anyhow::Result<()> { Ok(()) }
}
```

Composites one frame: background, screen panel under the camera zoom, webcam panel, effect passes, layers. `hold` keeps this picture as the one the next change-over leaves. Implemented by `GpuEngine` and `CpuEngine`; only the GPU one does anything in `hold`.

## select_engine

```rust
pub fn select_engine(ow: u32, oh: u32) -> Box<dyn FrameEngine>
```

The GPU engine for this output size, or the CPU one when there is no device.

## cover_rect

```rust
pub fn cover_rect(src: (u32, u32), panel: (f32, f32)) -> RectF
```

The largest centred part of a `src` picture with the panel's aspect. The webcam is decoded once at its own shape and every panel crops it this way, so no panel stretches it.

## Form

```rust
pub enum Form { Box { rect: [f32; 4], round: f32, }, Sheet { key: (u64, u32), size: (u32, u32), px: Arc<Vec<u8>>, } }
```

The shape of an object at one moment. A sheet has a key, so that it is sent to the graphics card only once.

## ShapeIn

```rust
pub struct ShapeIn { pub form: Form, pub there: f32 }
```

`there` is how much of it there is, for coming and going softly.

## FrameEngine::glance

```rust
fn glance(&mut self, f: &FrameIn) -> anyhow::Result<()>
```

Draws a picture that nobody sees, for effects that look back at it later.

## FrameEngine::forget_pasts

```rust
fn forget_pasts(&mut self)
```

Forgets every picture effects have kept. Called before a still and before playing begins.
