# src-tauri/src/export/looks/ink/atlas/draw/picture.rs

Draws an emoji with its colours.

## FINE

```rust
const FINE: usize = 4;
```

How many points across and down decide the colour of one texel. Each of them lies in a layer or beside it, never half, so no light line shows where two layers share an edge.

## over

```rust
fn over(under: &mut [u8; 4], tone: [u8; 4])
```

Lays a colour over another.

## picture

```rust
pub fn picture(parts: &[Part], em: f32, from: [f32; 2], [w, h]: [usize; 2]) -> Vec<u8>
```

The layers of an emoji, one over the other: RGBA with the opacity already in the colours. `from` is the top left corner, seen from the start of the baseline.
