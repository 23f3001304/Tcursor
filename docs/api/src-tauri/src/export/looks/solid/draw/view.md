# src-tauri/src/export/looks/solid/draw/view.rs

From the scene to the picture: where every corner of every face is seen, and which faces can be seen at all.

## View

```rust
pub struct View {
    pub place: Place,
    pub turned: Place,
    pub level: Place,
    pub near: f32,
    pub half: [f32; 2],
    pub unit: f32,
}
```

From the world to what is seen: x to the right and y up in short sides of the picture from its middle, z towards the eye.

## View::of

```rust
pub fn of(e: &Eye, w: usize, h: usize) -> View
```

The view of an eye on a picture of `w` by `h` pixels.

## View::to_eye

```rust
pub fn to_eye(&self, p: P3) -> P3
```

The way from a point to the eye.

## View::ray

```rust
pub fn ray(&self, x: f32, y: f32) -> [P3; 2]
```

The ray through a pixel: where it starts and which way it goes.

## Eye::spot

```rust
pub fn spot(&self, p: P3, w: usize, h: usize) -> Option<[f32; 2]>
```

Where a point of the scene lies on a picture of this size, from its top left corner. None when it is behind the eye.

## Spot

```rust
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub one: f32,
    pub deep: f32,
}
```

A corner on the picture. `one` and `deep` run in a straight line from pixel to pixel; `deep` is larger the nearer it is.

## Corner

```rust
pub struct Corner {
    pub at: P3,
    pub normal: P3,
    pub uv: [f32; 2],
    pub spot: Spot,
}
```

A corner of a body before the eye.

## Face

```rust
pub struct Face {
    pub corners: [u32; 3],
    pub sides: [[f32; 3]; 3],
    pub deep: [f32; 3],
    pub depths: [f32; 2],
    pub room: [f32; 4],
    pub round: [f32; 3],
    pub bend: f32,
    pub way: P3,
}
```

A face on the picture. `sides` are 0 on each side of it and larger inside: x, y and a constant. `deep` is its depth in the same way.

## Seen

```rust
pub struct Seen {
    pub corners: Vec<Corner>,
    pub faces: Vec<Face>,
}
```

One thing as it is seen: all its corners, and the faces that can be on the picture.

## seen

```rust
pub fn seen(scene: &Scene, v: &View) -> Vec<Seen>
```

All things as the eye sees them, in the order of the scene. A thing with a corner that is no number or very far away is left out. Faces that reach behind the eye are cut.
