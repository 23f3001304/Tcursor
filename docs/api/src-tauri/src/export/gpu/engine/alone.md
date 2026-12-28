# src-tauri/src/export/gpu/engine/alone.rs

The recorded window, and the webcam, as pictures of their own for looks that need them.

## MOST

```rust
const MOST: u32 = 4096;
```

The largest long edge of the window's own picture.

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

## face_numbers

```rust
fn face_numbers(f: &FrameIn, dims: (u32, u32)) -> Option<Uniforms>
```

The same for the webcam: its whole picture on a layer of the window's size. `None` without a webcam.
