# src-tauri/src/objects/find/drawn/steady.rs

Keeps an edge still where the picture is still.

## Steady

```rust
pub struct Steady { was: Option<(Vec<u8>, Vec<u8>)> }
```

The last picture and its shape.

## changed

```rust
fn changed(now: &[u8], was: &[u8], (w, h): (usize, usize)) -> Vec<f32>
```

How much the picture has changed around every point.

## middle

```rust
fn middle(all: &[f32]) -> f32
```

The usual change, which is the noise of the film.

## Steady::next

```rust
pub fn next(&mut self, rgb: &[u8], size: (usize, usize), mut mask: Vec<u8>) -> Vec<u8>
```

Mixes the shape with the last one wherever the picture has not changed by more than its noise.
