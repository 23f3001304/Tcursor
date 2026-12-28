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

## Face::middle

```rust
pub fn middle(&self, [x, y]: [f32; 2]) -> f32
```

How deep it is at a spot, as if it went on without end.

## plane

```rust
pub fn plane(s: [Spot; 3]) -> Option<([[f32; 3]; 3], [f32; 3], f32)>
```

The sides of a face around its corners and how it gets deeper. None when it has no size, or is so thin (`THIN`, a millionth of its longest side) that only the rounding of its numbers would be seen.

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
