# src-tauri/src/export/looks/solid/draw/tile/cover/moving.rs

Faces that move while the picture is shown. Each of the 16 spots of a pixel is looked at at its own time, and of something fast four neighbouring pixels take other times too, so that its edge is even.

## Moving

```rust
pub type Moving = ([Spot; 3], [Way; 3]);
```

The corners of a face on the picture and their ways.

## when

```rust
pub fn when(ways: &[Way; 3], spot: usize, m: [f32; 2]) -> f32
```

When the pixel around `m` looks at a face with one of its spots, from -1 (the shutter opens) to 1 (it closes).

## moved

```rust
pub fn moved(spots: [Spot; 3], ways: &[Way; 3], t: f32) -> [Spot; 3]
```

The corners of a face at that time.

## Cover::moved

```rust
pub fn moved<'a>(&mut self, f: Moving, id: u32, from: [usize; 2], face: impl Fn(u32) -> &'a Face)
```

Lays a solid face that moves.

## Cover::moved_over

```rust
pub fn moved_over<'a>(&mut self, f: Moving, id: u32, from: [usize; 2], face: impl Fn(u32) -> &'a Face)
```

Lays a see-through one, after every solid one.
