# src-tauri/src/export/looks/ink/pen/shots.rs

Motion blur of a page: it is drawn as it is when the shutter opens and as it is when it closes, and this makes the pictures in between.

## LEAST

```rust
const LEAST: f32 = 0.8;
```

A movement of fewer pixels is not blurred.

## EACH

```rust
const EACH: f32 = 1.6;
```

For how many pixels of movement there is one picture.

## MOST

```rust
const MOST: usize = 40;
```

The most pictures for one frame.

## NEAR

```rust
const NEAR: f32 = 0.05;
```

Corners nearer to the eye than this do not count.

## Side

```rust
pub struct Side<'a> { pub quads: &'a [Quad], pub marks: &'a [u32] }
```

All quads of one moment, and whom each belongs to (`Pen::belongs`).

## Pair

```rust
type Pair = (Option<usize>, Option<usize>);
```

The same thing at both moments.

## runs

```rust
fn runs(marks: &[u32]) -> Vec<(u32, Range<usize>)>
```

Neighbours that belong to the same one.

## pairs

```rust
fn pairs(a: &Side, b: &Side) -> Vec<Pair>
```

Matches the things of two moments by whom they belong to. A new part therefore never makes the others fly.

## turn

```rust
fn turn(q: &Quad) -> Turn
```

The place of a quad.

## moves

```rust
fn moves(a: &Quad, b: &Quad, [w, h]: [f32; 2]) -> f32
```

How far something moves where it can be seen, in units of the page.

## between

```rust
fn between(a: &Quad, b: &Quad, p: f32) -> Quad
```

A quad on its way.

## shots

```rust
pub fn shots(a: Side, b: Side, page: [f32; 2], k: f32) -> (Vec<Quad>, Vec<usize>)
```

All pictures one after the other, and where each ends. When nothing moves there is one.
