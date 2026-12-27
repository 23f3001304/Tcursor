# src-tauri/src/export/cursor/draw/sprite.rs

A decoded cursor sprite and the filtered sampling it is stamped with.

## Level

```rust
struct Level { px: Vec<[f32; 4]>, w: usize, h: usize }
```

One size of the sprite, premultiplied BGRA.

## Art

```rust
pub struct Art { levels: Vec<Level>, pub ink: [f32; 4] }
```

The sprite's mip chain, halved down to 8 texels on the long side. `ink` is the texel box holding everything visible (`x0, y0, x1, y1`).

## SOLID

```rust
const SOLID: u8 = 250;
```

The opacity from which a pixel counts as part of the pointer and not of its shadow.

## CursorSprite

```rust
pub struct CursorSprite { pub bgra: Vec<u8>, pub w: u32, pub h: u32, pub hot: (f32, f32), pub canvas_h: u32, pub art: Arc<Art> }
```

A content-tight sprite. `hot` is the hotspot as fractions of `w x h`. `canvas_h` is the height of the canvas it was drawn on, so all shapes of a pack keep their relative sizes. `art` is the sampled form of `bgra`.

## decode_sprite

```rust
pub fn decode_sprite(png: &[u8], hot: (f32, f32)) -> Option<CursorSprite>
```

Decodes a PNG with `ffio::decode_cursor` (crop to content, re-base the hotspot). `None` when it cannot be decoded.

## whole

```rust
fn whole(bgra: &[u8], w: u32, h: u32) -> Level
```

The full-size premultiplied level. Premultiplying keeps the colour of transparent texels out of the edges.

## halved

```rust
fn halved(l: &Level) -> Level
```

The next level: each texel is a quarter of the sum of its 2 by 2 block.

## ink_of

```rust
fn ink_of(l: &Level) -> [f32; 4]
```

The box of texels with alpha above 0.

## Art::new

```rust
fn new(bgra: &[u8], w: u32, h: u32) -> Self
```

Builds the chain and the ink box.

## Art::sample

```rust
pub fn sample(&self, at: (f32, f32), foot: (f32, f32)) -> [f32; 4]
```

The premultiplied colour around texel point `at`, averaged over `foot` texels a side: a tent as wide as the output pixel and never narrower than one texel, read from the level that matches the smaller footprint.

## CursorSprite::new

```rust
pub fn new(bgra: Vec<u8>, w: u32, h: u32, hot: (f32, f32), canvas_h: u32) -> Self
```

A sprite with its sampled form built.

## CursorSprite::invert

```rust
pub fn invert(&mut self)
```

Inverts the colours for a dark theme, keeps alpha, and rebuilds `art`. Only solid pixels (`SOLID`) are inverted. Clearer ones are the shadow and the edge that melts into it: they turn black, or the dark shadow would become a white glow.
