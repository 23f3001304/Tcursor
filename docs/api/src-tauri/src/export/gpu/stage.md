# src-tauri/src/export/gpu/stage.rs

Test-only fixtures for the engine tests: solid and banded pictures, panels, and a scene that both engines can draw.

## solid

```rust
pub fn solid(w: u32, h: u32, px: [u8; 4]) -> Vec<u8>
```

A one-colour BGRA picture.

## bands

```rust
pub fn bands(w: u32, h: u32, colours: &[[u8; 4]]) -> Vec<u8>
```

Equal vertical stripes of the given colours.

## panel

```rust
pub fn panel(x: f32, y: f32, w: f32, h: f32, alpha: f32) -> Panel
```

A square-cornered panel without a ring.

## nowhere

```rust
pub fn nowhere() -> Panel
```

A panel that draws nothing.

## at

```rust
pub fn at(out: &[u8], ow: u32, x: u32, y: u32) -> [u8; 4]
```

One pixel of a BGRA frame.

## Stage

```rust
pub struct Stage { pub dims: (u32, u32), pub screen: (Vec<u8>, u32, u32), pub webcam: Option<(Vec<u8>, u32, u32)>, pub bg: Vec<u8>, pub bg_rev: u64, pub scene: Scene, pub cam: Camera, pub layers: [Layer; 2] }
```

Owned inputs of one `FrameIn`.

## Stage::new

```rust
pub fn new(ow: u32, oh: u32, bg: [u8; 4], screen: (Vec<u8>, u32, u32)) -> Self
```

A stage with a flat background, the screen converted to nv12, no panels and no zoom.

## Stage::webcam

```rust
pub fn webcam(&mut self, bgra: &[u8], w: u32, h: u32)
```

Sets the webcam picture, converted to nv12.

## Stage::frame

```rust
pub fn frame(&self) -> FrameIn<'_>
```

The stage as a `FrameIn` (BT.709, no outgoing pictures, no effects).

## Stage::engines

```rust
pub fn engines(&self) -> Vec<(&'static str, Box<dyn FrameEngine>)>
```

The CPU engine, and the GPU engine when there is a device.

## Stage::shots

```rust
pub fn shots(&self) -> Vec<(&'static str, Vec<u8>)>
```

The stage rendered in BGRA by every engine.

## shot

```rust
pub fn shot(e: &mut dyn FrameEngine, f: &FrameIn, want: Pixels) -> Vec<u8>
```

Renders one frame and returns its bytes; panics on failure.
