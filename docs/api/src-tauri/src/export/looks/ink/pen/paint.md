# src-tauri/src/export/looks/ink/pen/paint.rs

Colours and gradients.

## Rgb

```rust
pub type Rgb = [f32; 3];
```

A colour, 0 to 1 for red, green and blue.

## hex

```rust
pub const fn hex(v: u32) -> Rgb
```

The colour 0xRRGGBB.

## INK

```rust
pub const INK: Rgb = hex(0x0e1a2f);
```

Dark words.

## PAPER

```rust
pub const PAPER: Rgb = hex(0xfbfaf7);
```

Light words and cards.

## NIGHT

```rust
pub const NIGHT: Rgb = hex(0x060c1c);
```

Shadows and what darkens a picture.

## light

```rust
pub fn light(c: Rgb) -> f32
```

How light a colour looks, 0 to 1.

## on

```rust
pub fn on(c: Rgb) -> Rgb
```

Dark or light words, whichever can be read on this colour.

## Paint

```rust
pub struct Paint {
    pub tones: [Rgb; 4],
    pub alphas: [f32; 4],
    pub at: [f32; 2],
    pub from: P2,
    pub to: P2,
}
```

A colour, or up to four of them along a line, each with its opacity. `at` holds where the two in the middle stand.

## two

```rust
pub fn two(a: (Rgb, f32), b: (Rgb, f32), from: P2, to: P2) -> Paint
```

A gradient of two colours from one point to another.

## four

```rust
pub fn four(stops: [(Rgb, f32); 4], at: [f32; 2], from: P2, to: P2) -> Paint
```

A gradient of four colours.

## thin

```rust
pub fn thin(mut self, alpha: f32) -> Paint
```

The same paint with less opacity.

## seen

```rust
pub fn seen(&self) -> bool
```

Whether anything of it can be seen.

## along

```rust
pub fn along(&self) -> [f32; 3]
```

The line of the colours as a sum, which the shader can work out quickly.

## colour_in_one

```rust
pub fn colour_in_one(c: Rgb) -> f32
```

Three bytes in one number.

## two_in_one

```rust
pub fn two_in_one(a: f32, b: f32) -> f32
```

Two opacities of twelve bits in one number.
