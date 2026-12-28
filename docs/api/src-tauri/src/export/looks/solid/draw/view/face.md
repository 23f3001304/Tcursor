# src-tauri/src/export/looks/solid/draw/view/face.rs

One face on the picture.

## Face

```rust
pub struct Face {
    pub corners: [u32; 3],
    pub sides: [[f32; 3]; 3],
    pub deep: [f32; 3],
    pub depths: [f32; 2],
    pub room: [f32; 4],
    pub round: [f32; 3],
    pub bulge: f32,
    pub bend: f32,
    pub way: P3,
}
```

A face on the picture. `sides` are 0 on each side of it and larger inside: x, y and a constant. `deep` is its depth in the same way.

## face

```rust
pub fn face(corners: [u32; 3], c: [&Corner; 3], front: f32) -> Option<Face>
```

The face between three corners. None when it is seen from behind and `front` says which side is the outside, or when nothing of it can be seen.

## cut

```rust
pub fn cut(c: [&Corner; 3], v: &View) -> Vec<Corner>
```

What is left of a face in front of the eye, as new corners in order.
