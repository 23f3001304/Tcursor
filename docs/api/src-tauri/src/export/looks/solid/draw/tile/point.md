# src-tauri/src/export/looks/solid/draw/tile/point.rs

The point of a surface that a pixel shows.

## Point

```rust
pub struct Point {
    pub thing: u32,
    pub at: P3,
    pub normal: P3,
    pub bend: f32,
    uv: [f32; 2],
    across: [[f32; 2]; 2],
}
```

A point of a surface: where it is before the eye, which way it looks and what lies on it.

## Point::flat

```rust
pub fn flat(thing: u32, at: P3, normal: P3) -> Point
```

A point of a flat thing without a picture, for the floor.

## Point::on

```rust
pub fn on(set: &Set, id: Id, [x, y]: [f32; 2]) -> Point
```

The point of a face that lies under a spot of the picture.

## Point::over

```rust
pub fn over(set: &Set, id: Id, mask: Mask, m: [f32; 2]) -> Point
```

A face that covers only a part of the pixel around `m`, seen in the middle of that part.

## Point::beside

```rust
pub fn beside(&self, o: &Point) -> bool
```

On the same surface, close enough to share its light.

## Point::alike

```rust
pub fn alike(&self, o: &Point) -> bool
```

On the same surface and also looking nearly the same way.

## Point::near

```rust
pub fn near(&self, set: &Set, id: Id) -> bool
```

Whether a face goes on where this point lies.

## Point::stuff

```rust
pub fn stuff(&self, set: &Set) -> Stuff
```

What the thing is made of here, with the colour of its picture.

## groups

```rust
pub fn groups(set: &Set, list: &[Id], ids: &[u32; SPOTS], m: [f32; 2]) -> Vec<(Point, Mask)>
```

What is seen in a pixel around `m`, with the spots each covers. Small faces of one round surface are one.
