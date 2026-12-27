# src-tauri/src/export/looks/ink/words/said/pop.rs

`pop-word`: a word jumps out of every click.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

The two texts in turn, for the first, the second, the third click and so on. `Now::clicks` counts them from the start of the block, so a word does not change while it is there.

## word

```rust
fn word(pen: &mut Pen, b: &Block, [x, y]: [f32; 2], age: f32, look: usize, tone: Rgb)
```

One word: above the click, or below it when there is no room, and always on the page. The tail of the bubble keeps pointing at the click.
