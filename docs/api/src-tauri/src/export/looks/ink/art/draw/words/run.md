# src-tauri/src/export/looks/ink/art/draw/words/run.rs

A cut that runs through a text: each letter has a width, a weight and a slant of its own by its place in it. It is what a formula with `u` in `stretch`, `weight` or `slant` comes to.

## recut

```rust
fn recut(b: &mut Block, letter: usize, to: impl Fn(Axes) -> Axes) -> f32
```

Cuts one letter anew and answers how much wider it has become, in ems. Letters that hang together, as in Arabic, and fonts with one cut stay as they are.

## run

```rust
pub fn run(all: &mut Laid, side: Side, to: impl Fn(Axes, f32) -> Axes)
```

Gives every letter the cut that `to` says for its place from 0 to 1, and sets the lines anew around them. The left, the middle or the right of each line stays where it is, by `side`.
