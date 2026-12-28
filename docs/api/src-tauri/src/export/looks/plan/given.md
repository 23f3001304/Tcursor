# src-tauri/src/export/looks/plan/given.rs

Test data only: a ten second video with a pointer that crosses the window, three clicks and one spoken line.

## Given

```rust
pub struct Given<'a> { pub scene: &'a Scene, pub out: (u32, u32), pub screen: (u32, u32), pub cam: Camera, pub clicks: Vec<Click>, pub captions: Vec<Caption>, pub webcam: bool }
```

`out` is the picture size and `screen` the recording size, in pixels.

## ALL_MS

The length of the video, 10000 ms.

## Given::new

Builds it for a scene: camera centred at zoom 1, clicks at 1050, 2000 and 4000 ms, no webcam.

## Given::at

The `Moment` at an output time. The pointer moves left to right, and the frame before has a camera slightly to the left so that there is motion to read.

## Given::look

```rust
pub fn look(key: &str, start_ms: u32, end_ms: u32) -> Look
```

A look as the editor makes it, with the box, parts, written effect or drawing it needs. A graphic gets the ready-made `big-number`.

## calm

```rust
fn calm() -> &'static Guard
```

A film without any flash.
