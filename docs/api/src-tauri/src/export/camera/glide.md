# src-tauri/src/export/camera/glide.rs

The way from one framing to another.

## RHO

How far the camera steps back on a long way. 0 never does, 2 a lot.

## glide

```rust
pub fn glide(from: Camera, to: Camera, e: f32, frame_w: f32) -> Camera
```

After van Wijk and Nuij, "Smooth and efficient zooming and panning" (2003). Everything on the picture keeps growing at one pace, the goal comes straight towards its place, and on a long way the camera steps back a little to show where it goes.

*Why not blend the middle and the size each on its own:* with a zoom above 2 the goal then drifts away from the middle before it comes closer.

`e` is the eased progress. At 0 and 1 the two framings come back exactly.
