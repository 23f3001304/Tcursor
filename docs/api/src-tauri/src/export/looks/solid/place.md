# src-tauri/src/export/looks/solid/place.rs

Points, ways and places in space, and the sums with them.

## P3

```rust
pub type P3 = [f32; 3];
```

A point, a way or a colour.

## add

```rust
pub fn add(a: P3, b: P3) -> P3
```

Both together.

## sub

```rust
pub fn sub(a: P3, b: P3) -> P3
```

The way from `b` to `a`.

## by

```rust
pub fn by(a: P3, k: f32) -> P3
```

`k` times as long.

## dot

```rust
pub fn dot(a: P3, b: P3) -> f32
```

How far two ways go the same way: the cosine between them when both are one unit long.

## cross

```rust
pub fn cross(a: P3, b: P3) -> P3
```

A way square to both.

## long

```rust
pub fn long(a: P3) -> f32
```

The length.

## unit

```rust
pub fn unit(a: P3) -> P3
```

The same way, one unit long. Something without a length points up.

## mix

```rust
pub fn mix(a: P3, b: P3, t: f32) -> P3
```

From `a` at 0 to `b` at 1.

## Place

```rust
pub struct Place(pub [[f32; 4]; 3]);
```

Where a thing stands, how it is turned and how large it is: three rows of x, y, z and shift. x goes to the right, y up and z towards the one who looks.

## Place::STILL

```rust
pub const STILL: Place = ..;
```

Changes nothing.

## Place::at

```rust
pub fn at([x, y, z]: P3) -> Place
```

Moved, nothing else.

## Place::sized

```rust
pub fn sized([x, y, z]: P3) -> Place
```

Larger or smaller around the middle.

## Place::turned

```rust
pub fn turned(by: P3) -> Place
```

Turned around x, then around y, then around z, in degrees.

## Place::spun

```rust
pub fn spun(q: [f32; 4]) -> Place
```

A turn as a file keeps it: x, y, z, w of a quaternion.

## Place::after

```rust
pub fn after(&self, first: &Place) -> Place
```

First `first`, then this.

## Place::put

```rust
pub fn put(&self, p: P3) -> P3
```

Where a point goes.

## Place::column

```rust
pub fn column(&self, c: usize) -> P3
```

Where one of the three axes points, not one unit long.

## Place::leaning

```rust
pub fn leaning(&self) -> [P3; 3]
```

How a normal is turned by it: square to the surface, also when that was squeezed or mirrored.

## Place::undone

```rust
pub fn undone(&self) -> Place
```

The way back.

## Place::mirrored

```rust
pub fn mirrored(&self) -> bool
```

Left and right are swapped, and with them the outside and the inside.

## Place::sound

```rust
pub fn sound(&self) -> bool
```

Whether every number in it is one.

## lean

```rust
pub fn lean(m: &[P3; 3], n: P3) -> P3
```

Turns a normal with what `leaning` gives.
