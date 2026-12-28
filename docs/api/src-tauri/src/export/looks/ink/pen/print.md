# src-tauri/src/export/looks/ink/pen/print.rs

Laying whole pictures on the page: those from the shelf, which go through the atlas of the letters, and those of the recording, which already lie on the graphics card.

## Print

```rust
pub struct Print { pub shown: Option<([f32; 4], f32)>, pub alpha: f32, pub light: Rgb, pub tint: [Rgb; 2], pub much: f32, pub soft: f32, pub tube: f32, pub alone: bool, pub back: Option<f32> }
```

How a picture is laid. `shown` is the box in which it can be seen and the radius of its corners. `light` multiplies its colours: white leaves them, yellow is a felt pen. `tint` takes the place of its dark and its light parts as far as `much` says. `soft` is how many units it is out of focus and `tube` how much it looks like an old television. `alone` is a cut-out, with nothing around the object. `back` draws only its shape, so many units larger and in the colour of `light`: the line around it, or its shadow.

## Print::seen

```rust
pub fn seen(alpha: f32) -> Print
```

All of the picture as it is, at this alpha.

## Print::paint

```rust
fn paint(&self) -> Paint
```

The tint and the light packed into the four tones of a quad.

## Print::edge

```rust
fn edge(&self, k: f32) -> Edge
```

The rest in the numbers of a quad's edge. `k` is how much the picture's own units are smaller than those of the page.

## Pen::grows

```rust
pub fn grows(&self) -> f32
```

How much larger things get at the current place than their own units say.

## Pen::image

```rust
pub fn image(&mut self, name: &str, of: Arc<Image>, on: [f32; 4], p: &Print)
```

A picture over a box: left, top, width and height. A box of other proportions stretches it. `name` must stand for its content (`letters/fonts/pictured.md`).

## Pen::sharp

```rust
pub fn sharp(&mut self, name: &str, of: Arc<Image>, on: [f32; 4], alpha: f32)
```

`image` for a picture that has as many pixels as it takes here.

## Pen::lay

```rust
fn lay(&mut self, glyph: Glyph, [x, y, w, h]: [f32; 4], p: &Print)
```

Lays the glyph of a picture. The box in which it is seen goes into the quad in the glyph's own units.

## Pen::film

```rust
pub fn film(&mut self, nth: usize, [x, y, w, h]: [f32; 4], p: &Print)
```

One of the pictures of the recording (`core/films.md`). `[x, y, w, h]` is the box that all of it would take.
