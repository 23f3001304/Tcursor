# src-tauri/src/export/looks/ink/words/loose/board/mod.rs

`flip-board`: a board of flaps, as in an old station.

## SIZE

```rust
const SIZE: f32 = 0.98;
```

How large a letter is beside the width of its flap.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

The board. Every flap turns through other signs until it finds its own, in the direction in which the words are read. Words that are read from the right end at the right edge of the board.

## Shown

```rust
enum Shown<'a> {
    Nothing,
    // Any sign, always the same for the same two numbers.
    Any(usize, usize),
    Own(&'a Face, &'a Block),
}
```

What a flap shows: nothing, any sign while it still turns, or what belongs there.

## Tile

```rust
struct Tile {
    mid: [f32; 2],
    // The width of one column, and how many of them it takes.
    one: f32,
    columns: usize,
    high: f32,
    size: f32,
    tone: Rgb,
}
```

One flap, as wide as the columns it takes.

## draw

```rust
fn draw(&self, pen: &mut Pen, now: Shown, was: Shown, f: f32)
```

The upper half falls down: first the old sign folds away, then the new one unfolds.

## half

```rust
fn half(&self, pen: &mut Pen, shown: Shown, top: bool, open: f32, dim: f32)
```

One half of a flap, cut from the whole sign.
