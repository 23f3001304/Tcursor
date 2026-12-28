# src-tauri/src/export/gpu/engine/shapes.rs

Works out where the shape of each object lies: from the pixels of the recording to the window's picture, or to the webcam's panel in the finished one.

## lays

```rust
pub fn lays(f: &FrameIn, l: &LooksIn) -> [Vec<Option<Lay>>; 2]
```

One entry for each shape of the plan and one for each object that its drawings cut out. None where the object is not there at this moment.

## lay

```rust
fn lay(f: &FrameIn, s: &Shape, seen: &ShapeIn, whole: bool) -> Option<Lay>
```

The numbers for `fs_lay` (`only.wgsl`). A shape on the screen gets a sheet of its own over the window's picture, so it goes wherever the window goes. One in the webcam is laid straight into the finished picture, as wide and as round as the panel is, except when a drawing cuts it out (`whole`).

## at_most

```rust
fn at_most((w, h): (u32, u32), most: u32) -> (u32, u32)
```

The size with the longer side cut to `most`.
