# src-tauri/src/export/looks/ink/letters/block.rs

Words set into lines. In a text that is read from the right, lines at the left are flush with the right edge of the block, and the words of a line stand in the order that `text::order` gives them. Lines are made about equally long, which looks better than a full first line with one word below it.

## Align

```rust
pub enum Align {
    Left,
    Middle,
    Right,
}
```

On which side the lines begin or end. The anchor of the block lies on the same side.

## Room

```rust
pub struct Room {
    pub wide: f32,
    pub high: f32,
    pub rows: usize,
}
```

How much space there is, and how many lines at most.

## Spot

```rust
pub struct Spot {
    pub letter: usize,
    pub x: f32,
    pub y: f32,
    pub wide: f32,
    pub word: usize,
    pub row: usize,
}
```

A letter in its place: its left edge and the middle of its line, from the anchor of the block, and its word and row.

## mid

```rust
pub fn mid(&self) -> f32
```

The middle of the letter.

## Line

```rust
pub struct Line {
    pub x: f32,
    pub y: f32,
    pub wide: f32,
    pub spots: Range<usize>,
    pub words: Range<usize>,
}
```

One line with its letters and words.

## Block

```rust
pub struct Block {
    pub text: Text,
    pub size: f32,
    pub wide: f32,
    pub high: f32,
    pub lines: Vec<Line>,
    pub spots: Vec<Spot>,
}
```

The words in their places. The anchor is the middle of the height, at the left, the middle or the right.

## fit

```rust
pub fn fit(mut text: Text, size: f32, room: Room, align: Align) -> Block
```

The words at `size`, wrapped into the room. A line more is tried before the words get much smaller: a line count is only taken when it keeps 78 % of the wanted size.

### Behaviors

- `long_words_wrap_first_and_then_get_smaller`
- `every_letter_lies_within_its_block`

## at

```rust
pub fn at(mut text: Text, size: f32, wide: f32, align: Align) -> Block
```

The words at `size` itself, in as many lines as they need. For lists, where all parts have one size. Only a word that is wider than a line makes them smaller.

## empty

```rust
pub fn empty(&self) -> bool
```

Whether there is nothing to draw.

## word

```rust
pub fn word(&self, line: &Line, word: usize) -> Range<usize>
```

The letters of a word in its line.

## span

```rust
pub fn span(&self, spots: Range<usize>) -> [f32; 2]
```

The left and the right edge of these letters, whichever way they are read.

## whole

```rust
pub fn whole(&self, spot: usize) -> Option<Range<usize>>
```

The letters that hang together from this one on, if it is the first of them.

## units

```rust
pub fn units(&self) -> Vec<Range<usize>>
```

All letters in the groups that have to move as one: each for itself, unless they hang together.

## Block::mid

```rust
pub fn mid(&self, on: &Range<usize>) -> [f32; 2]
```

The middle of such a group.

## inset

```rust
pub fn inset(&self, column: f32, back: bool) -> f32
```

Where the block begins in a column whose texts are read from the right (`back`) or from the left.

## stands_out

```rust
pub fn stands_out(&self) -> [f32; 2]
```

How far marks stand out of the block at its top and its bottom. 0 for plain text.

## reach

```rust
pub fn reach(&self, least: f32) -> [f32; 2]
```

How far a line needs to be seen above and below its middle, at least `least` ems. For what clips a line.

### Behaviors

- `mixed_words_stand_in_the_order_in_which_they_are_read`
- `words_do_not_lie_on_each_other_in_a_mixed_line`
- `lines_from_the_right_end_at_the_right`
- `tied_words_stay_on_one_line`
- `joined_letters_move_as_one_group`
