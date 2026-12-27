# src-tauri/src/export/looks/ink/letters/shape/mod.rs

Finds the letters of texts in which a letter depends on its neighbours: Arabic, Hebrew, the Indian scripts, Thai, Lao, Khmer, Myanmar, Tibetan and a few more, and emoji. DirectWrite does the shaping (`windows`); where it is missing, letters stand one after the other as in plain text.

Plain Latin, Greek, Cyrillic, Chinese, Japanese and Korean texts never come here: `needs` sends them the old way, letter by letter, so their pictures stay as they were.

Emoji are smaller than their font has them and lose a part of the empty room at their sides, so that they fit between words.

## Bit

```rust
pub enum Bit {
    // A sign that only stands after the one before it.
    Sign(char),
    // What is drawn as one letter: its glyphs with their places from its left end, in ems.
    Letter {
        parts: Vec<Part>,
        wide: f32,
        strung: bool,
        coloured: bool,
    },
}
```

A part of a run. `Sign` is a plain letter that is placed as in Latin text. `Letter` is what is drawn and moves as one, with all its glyphs in place; `strung` says that no extra space goes behind it.

## Run

```rust
pub struct Run {
    // How deep it lies in texts of the other direction: odd ones run to the left.
    pub level: u8,
    // The level of the space in front of it, if there is one.
    pub air: Option<u8>,
    // Without a space, a line may still break in front of it unless it is tied.
    pub tied: bool,
    pub bits: Vec<Bit>,
}
```

Letters that follow each other without a space and in one direction, in reading order. An odd `level` is read from the right. `air` is the level of the space in front of the run, and `tied` says that no line may break there.

## Flow

```rust
pub struct Flow {
    pub back: bool,
    pub runs: Vec<Run>,
}
```

A whole text. `back` says whether it is read from the right.

## needs

```rust
pub fn needs(words: &str) -> bool
```

Whether a text has to come here.

## reach

```rust
fn reach(s: &str, units: &[Unit], font: usize) -> usize
```

How many bytes are shaped together with the first letter: as long as the script, the direction and the font stay the same.

## unspaced

```rust
fn unspaced(c: char) -> bool
```

Scripts without spaces between their words. DirectWrite knows where a line may break.

## parts

```rust
fn parts(font: usize, c: &Cluster) -> Vec<Part>
```

The glyphs of a cluster as parts of one letter.

## picture

```rust
fn picture(s: &str) -> Option<Bit>
```

One emoji in colour. When the font has no picture for the whole sequence, its emoji stand next to each other.

## new

```rust
pub fn new(face: &Face, words: &str) -> Flow
```

Splits a text into runs and shapes them.

## push

```rust
fn push(&mut self, bit: Bit, level: u8, air: &mut Option<u8>, breaks: bool)
```

Adds a letter to the last run, or starts a new one after a space, at a place where a line may break, or when the direction changes.

## shape

```rust
fn shape(&mut self, font: usize, s: &str, text: &[u16], units: &[Unit], air: &mut Option<u8>)
```

Shapes a stretch in one font. If that fails, its letters are added as plain signs.

## under

```rust
fn under(&mut self, marks: &[Part], back: bool)
```

Puts a mark that takes no place of its own on the letter before it.

### Behaviors

- `arabic_letters_take_their_joined_forms`
- `a_mark_belongs_to_its_letter`
- `mixed_lines_know_their_directions`
- `thai_may_break_between_its_words`
- `an_emoji_is_one_letter_with_its_own_colours`
