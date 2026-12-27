# src-tauri/src/export/looks/ink/words/placed/rewrite.rs

`rewrite`: the first words are struck out and make room for better ones.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

The old words are crossed out, get smaller and move up; the new ones jump in letter by letter, or piece by piece where letters hang together. When one of the two is empty, the other one stands in the middle.

## strike

```rust
fn strike(pen: &mut Pen, b: &Block, line: &Line, q: f32, tone: Rgb)
```

A quick, slightly wavy line through a line of words, `q` from 0 to 1, in the direction in which they are read.
