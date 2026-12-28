# src-tauri/src/export/looks/ink/letters/text/mod.rs

Words, measured in ems but not yet set into lines. What moves as one is a letter: an accent, a vowel sign or a joined emoji part belongs to the letter before it.

Letters, words and lines are kept in the order in which they are read, also in Arabic. Only their places say where they stand, so an animation that goes from letter to letter follows the reader.

## Style

```rust
pub struct Style {
    pub font: Font,
    pub weight: u16,
    pub track: f32,
    pub leap: f32,
    pub even: bool,
}
```

How words are set: font, weight, the space after every letter (`track`) and the way from line to line (`leap`), both in ems. With `even` all figures take as much room as the widest one.

## Style::figure

```rust
fn figure(&self, c: char) -> Option<f32>
```

The room of the widest figure when `c` is one and all are to be as wide.

## face

```rust
pub fn face(&self) -> &'static Face
```

The letters of this style.

## Sign

```rust
pub struct Sign {
    pub glyph: Glyph,
    pub x: f32,
}
```

A drawn sign and its place in its letter.

## Letter

```rust
pub struct Letter {
    pub signs: Range<usize>,
    pub x: f32,
    pub wide: f32,
    // The piece it hangs together with, by its place in `Text::pieces`.
    pub piece: Option<usize>,
}
```

What moves as one: a letter with its accents. `piece` is the piece it belongs to, if it touches its neighbours.

## Piece

```rust
pub struct Piece {
    pub letters: Range<usize>,
    pub glyph: Glyph,
}
```

Letters that touch each other, as in Arabic. `glyph` has one outline around all of them, so that rims and shadows do not show where they meet.

## Word

```rust
pub struct Word {
    pub letters: Range<usize>,
    pub wide: f32,
    // The space in front of it: none when a line may break here without one, as in Chinese.
    pub gap: f32,
    // How deep it lies in texts of the other direction (odd ones run to the left), and so does its gap.
    pub level: u8,
    pub air: u8,
    // It belongs to the word before it: no line breaks between them.
    pub tied: bool,
    // Its script joins letters, as Arabic and Devanagari do.
    pub strung: bool,
}
```

A run of letters that stays on one line. `gap` is the space in front of it; it is 0 between Chinese and Japanese letters, where a line may break without one. A word with letters in two directions is several of these, `tied` together.

## Text

```rust
pub struct Text {
    pub style: Style,
    pub signs: Vec<Sign>,
    pub letters: Vec<Letter>,
    pub words: Vec<Word>,
    pub pieces: Vec<Piece>,
    // Whether the whole text is read from the right.
    pub back: bool,
    // How far shaped letters go above and below the middle of the line, in ems; 0 for others.
    pub tall: [f32; 2],
}
```

All words with their letters and signs. `tall` is 0 for plain text.

## new

```rust
pub fn new(style: Style, words: &str) -> Text
```

Measures the words. Texts that need shaping go through `flow`. Signs that cannot be seen (joiners, direction marks, control characters) take no place, and letters that no font has are left out.

## empty

```rust
pub fn empty(&self) -> bool
```

Whether there is nothing to draw.

## widest

```rust
pub fn widest(&self) -> f32
```

The width of the widest word, in ems.

## split

```rust
pub fn split(&mut self, most: f32)
```

Parts words that are wider than `most` ems, such as a long web address, so that they can be wrapped. A joined word is cut between its pieces when that is possible.

### Behaviors

- `letters_that_touch_are_one_piece`
- `a_word_from_the_right_starts_at_its_right_end`
- `no_space_is_added_between_letters_that_hang_together`
- `a_long_joined_word_is_cut_between_its_pieces`
- `marks_get_more_room_between_the_lines`
