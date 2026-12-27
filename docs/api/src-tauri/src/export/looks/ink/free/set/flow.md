# src-tauri/src/export/looks/ink/free/set/flow.rs

Sets lines anew when the weight, the width or the room of letters changes while they move.

## Grown

```rust
pub struct Grown { pub weight: f32, pub width: f32, pub room: f32, pub word: f32 }
```

What is added to a letter's weight and width, how much of its place it takes, and how much its word takes of its own.

## SAME

```rust
pub const SAME: Grown
```

Nothing changed.

## grown

```rust
fn grown(g: &Glyph, by: &Grown, more: f32) -> Axes
```

The axes of a letter with the changes and `more` width, kept inside the font's range.

## made_up

```rust
fn made_up(bits: &[Bit], by: &[Grown]) -> f32
```

The extra width all letters of a line need so that the line keeps its length.

## Gaps

```rust
struct Gaps { last: Option<(usize, f32)>, before: f32, most: f32 }
```

How much of the space in front of a letter is left while a line closes up. It goes with the letter, with everything before it, and with the end of a word that is only half there, so a word that is gone takes one space along, not two.

## Gaps::next

```rust
fn next(&mut self, word: usize, room: f32) -> f32
```

The share of the space in front of the next letter.

## together

```rust
fn together(out: &mut [Bit], word: &[usize], gaps: &[f32], by: &[Grown])
```

Keeps the letters of a word at their own distances in a place that got larger or smaller, around its middle.

## Set::grown

```rust
pub fn grown(&self, by: &[Grown], side: Side, steady: bool) -> Vec<Bit>
```

The letters with the new cuts, rooms and places. With `steady` the line stays as long as it was, else it grows from the side it is aligned to. Only letters with `own` change shape.
