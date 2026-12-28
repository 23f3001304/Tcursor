# src-tauri/src/export/looks/solid/picture.rs

Looking up colours in a picture that lies on a body, without flicker when it is small or seen from the side.

## Picture::new

```rust
pub fn new(size: [u32; 2], data: Vec<u8>) -> Option<Picture>
```

Red, green, blue and opacity for each pixel, row by row from the top. None when the size is wrong.

## Picture::alone

```rust
pub fn alone(self) -> Picture
```

The same picture for something that shows it once, such as a card: what is looked at beyond its ends is its edge. Without it the blur of a card that goes by took in colours from its other side, as a bright line along the edge.

## Picture::colour

```rust
pub fn colour(&self, uv: [f32; 2], across: [f32; 2], down: [f32; 2]) -> [f32; 4]
```

The colour at `uv`, where one pixel of the result goes over `across` and `down` of the picture. It repeats beyond its ends.

## Copy

```rust
pub struct Copy {
    size: [u32; 2],
    data: Vec<u8>,
}
```

A smaller copy of a picture.
