# src-tauri/src/export/looks/ink/pen/drawn.rs

Drawing whole pictures and free shapes with the pen.

## FINE

```rust
const FINE: f32 = 4.0;
```

How many ems a filled shape is kept at, fine enough for its corners.

## WIDE

```rust
const WIDE: f32 = 1.0;
```

The same for soft edges and lines around it, coarser so that there is room for a wide edge.

## Pen::grows

```rust
pub fn grows(&self) -> f32
```

How much larger things get at the current place than their own units say.

## Pen::image

```rust
pub fn image(&mut self, name: &str, of: Arc<Image>, [x, y, w, h]: [f32; 4], alpha: f32)
```

A picture over a box. A box of other proportions stretches it. `name` must stand for its content (`letters/fonts/pictured.md`).

## Pen::sharp

```rust
pub fn sharp(&mut self, name: &str, of: Arc<Image>, on: [f32; 4], alpha: f32)
```

`image` for a picture that has as many pixels as it takes here.

## Pen::lay

Lays the glyph of a picture over a box: left, top, width, height.

## Pen::shape

```rust
pub fn shape(&mut self, lines: &[Vec<P2>], e: Edge, p: impl Into<Paint>)
```

Fills an outline of several lines. A hole goes around the other way. Lines of fewer than three points are left out. An `Edge` that is soft or further out draws its shadow or its light.
