# src-tauri/src/objects/find/edge/rays.rs

For every open point: which colours the object has near it, which colours are behind, and how much of each the point is.

## Side

```rust
pub enum Side { Out, In, Open }
```

Surely outside, surely inside, or open.

## Seen

```rust
struct Seen { tone: Tone, far: f32 }
```

A colour of one side and how far away it is.

## ways

```rust
fn ways(x: usize, y: usize) -> [(f32, f32); WAYS]
```

The directions to look in. They are turned a little from point to point, so that neighbours together look everywhere.

## like

```rust
fn like(all: &[Seen], own: Tone) -> f32
```

How well one of these colours fits.

## mixed

```rust
fn mixed(all: &[Seen]) -> f32
```

How different the colours of one side are among each other.

## share

```rust
fn share(own: Tone, inside: &[Seen], outside: &[Seen], said: f32) -> f32
```

How much of a point belongs to the object: from the pair of colours that explains it best, and from how it looks when no pair does. A colour that both sides have says nothing: then the mask is right. That keeps a dark coat whole before a dark street.

## worked_out

```rust
pub fn worked_out(pic: &[Plane; 3], calm: &[Plane; 3], open: &[Side], known: &[Side], said: &[f32], w: usize, far: usize) -> Vec<f32>
```

Does this for all open points of a picture.
