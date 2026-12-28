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

## ALIKE

```rust
const ALIKE: f32 = 0.03;
```

Two boxes are alike when they differ by no more than this part of their longer side.

## Side

```rust
pub struct Side<'a> { pub quads: &'a [Quad], pub marks: &'a [u32], pub units: &'a [f32] }
```

All quads of one moment, whom each belongs to (`Pen::belongs`), and how many of its own units are one of the drawing's (`Pen::finer`).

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

## lengths

```rust
fn lengths(kind: f32) -> Range<usize>
```

Which numbers of an edge are lengths. The first of a letter says how far it is eaten away, and the first two of a picture how much of a tube it is and how much of its colours is left.

## said

```rust
fn said(q: &Quad, k: f32, to: [f32; 2]) -> Quad
```

The same thing said in other units, of which `p` is what was `p * k + to` before. It looks exactly as it did: its box, its edges and what brings it onto the page all follow.

## over

```rust
fn over(near: &Quad, far: &Quad) -> Option<(f32, [f32; 2])>
```

How the box of one letter or shape lies over the box of another: how many times as large it is, and how far away. The room the atlas keeps around it does not count, as it is wider for small ones. Nothing for two that do not have the same proportions.

## between

```rust
fn between((a, ka): (&Quad, f32), (b, kb): (&Quad, f32), p: f32) -> Quad
```

A quad on its way, `p` from 0 to 1. `ka` and `kb` are the units of the two (see `Side`). *Why they matter:* a letter or a shape is said as large as it is on the page and made smaller again by its place, so at two moments it has two units. Mixing the size of one with the place of the other made everything that grows slide out of its upper left corner, up to 70 pixels in one frame. A shape that is cut anew for each size, and a letter that crosses into another grain, is laid over the other one (`over`) and grows evenly too.

## shots

```rust
pub fn shots(a: Side, b: Side, page: [f32; 2], k: f32) -> (Vec<Quad>, Vec<usize>)
```

All pictures one after the other, and where each ends. When nothing moves there is one.
