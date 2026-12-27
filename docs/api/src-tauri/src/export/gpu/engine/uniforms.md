# src-tauri/src/export/gpu/engine/uniforms.rs

The uniform block of `composite.wgsl`, built from a `FrameIn`.

## Uniforms

```rust
#[repr(C)]
pub struct Uniforms { pub screen, pub camera, pub view, pub size, pub shape, pub ring, pub live, pub span, pub cam, pub weight, pub foot, pub cam_foot, pub screen_k, pub cam_k: [f32; 4] }
```

Panel corners in output UV, the zoom centre and scale, panel sizes in pixels, radii and alphas, the webcam ring, the shown part of each picture in its own UV, the dissolve weights with the picture's size in pixels, a flag in `cam_foot` for a frame with looks (the webcam is then drawn by itself later), the source texels per output pixel (`foot`, `cam_foot`), and the colour matrices. The field order matches the WGSL struct.

## corners

```rust
fn corners(r: RectF, w: f32, h: f32) -> [f32; 4]
```

A rectangle as `min.xy, max.xy` divided by a size.

## foot

```rust
fn foot(shown: RectF, panel: RectF, zoom: f32) -> [f32; 2]
```

Source texels per output pixel on each axis.

## levels_down

```rust
fn levels_down(foot: [f32; 2]) -> u32
```

How many mip levels the shader can read for that footprint.

## Uniforms::of

```rust
pub fn of(f: &FrameIn, ow: u32, oh: u32) -> Self
```

Builds the block. A missing webcam gives camera alpha 0; a missing outgoing picture gives weight 1.

## Uniforms::live_levels

```rust
pub fn live_levels(&self) -> u32
```

Mips needed for the live screen (also used for the outgoing clip).

## Uniforms::span_levels

```rust
pub fn span_levels(&self) -> u32
```

Mips needed for the outgoing layout.

## Uniforms::cam_levels

```rust
pub fn cam_levels(&self) -> u32
```

Mips needed for the webcam.
