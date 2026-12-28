# src-tauri/src/export/looks/solid/draw/view/mod.rs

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

## View::from_pixel

```rust
pub fn from_pixel(self, [x, y]: [usize; 2]) -> View
```

The same picture, but only what lies to the right of and below a pixel of it.

## View::to_eye

```rust
pub fn to_eye(&self, p: P3) -> P3
```

The way from a point to the eye.

## View::spot

```rust
pub fn spot(&self, p: P3) -> Option<[f32; 2]>
```

Where a point is on the picture. None when it is behind the eye.

## View::from

```rust
pub fn from(&self, p: P3) -> P3
```

Where the eye is that sees a point.

## View::plane

```rust
pub fn plane(&self, at: P3, up: P3) -> P3
```

How deep a plane is for each pixel, as x, y and a constant.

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

## Way

```rust
pub type Way = [f32; 3];
```

How far a corner goes on the picture while it is shown, from the middle of that time to its end.

## Seen

```rust
pub struct Seen {
    pub corners: Vec<Corner>,
    pub faces: Vec<Face>,
    pub nearest: f32,
    pub ways: Vec<Way>,
}
```

One thing as it is seen: all its corners, and the faces that can be on the picture.

`ways` is empty when nothing of the thing moves.

## Seen::ways

```rust
pub fn ways(&self, f: &Face) -> Option<[Way; 3]>
```

The ways of the corners of a face, when it moves.

## seen

```rust
pub fn seen(scene: &Scene, v: &View, then: Option<&View>, size: [usize; 2]) -> Vec<Seen>
```

All things as the eye sees them, in the order of the scene, on a picture of `size` pixels. A thing with a corner that is no number or very far away is left out. Faces that reach behind the eye are cut. `then` is the view at the end of the time that the picture shows.
