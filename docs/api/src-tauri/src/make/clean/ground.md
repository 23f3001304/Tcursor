# src-tauri/src/make/clean/ground.rs

The colour of a plain ground at every place, found from the edge of the picture. Light may fall off over it.

## Tone

```rust
type Tone
```

A colour.

## Ground

```rust
pub struct Ground([[f32; 6]; 3])
```

One curved surface for each colour.

## EDGE

```rust
const EDGE: usize
```

The edge is this part of the shorter side.

## ROUNDS

```rust
const ROUNDS: usize
```

How often it fits and leaves out what does not belong.

## OFF

```rust
const OFF: f32
```

What is further off is no ground.

## terms

```rust
fn terms(x: f32, y: f32) -> [f32; 6]
```

The parts of the surface at a place.

## solve

```rust
fn solve(mut m: [[f64; 7]; 6]) -> Option<[f32; 6]>
```

The six numbers of a surface, from the least squares.

## middle

```rust
fn middle(mut all: Vec<f32>) -> f32
```

The middle value.

## Ground::of

```rust
pub fn of(p: &Pixels) -> Option<Self>
```

Finds it, or `None` when the edge is not plain.

## Ground::tone

```rust
fn tone(&self, t: &[f32; 6]) -> Tone
```

Its colour for given terms.

## Ground::at

```rust
pub fn at(&self, p: &Pixels, x: usize, y: usize) -> Tone
```

Its colour at a pixel.

## place

```rust
fn place(p: &Pixels, x: usize, y: usize) -> [f32; 2]
```

A pixel as x and y from -1 to 1.

## apart

```rust
pub fn apart(a: Tone, b: Tone) -> f32
```

How far two colours are apart, in the channel where they differ most.
