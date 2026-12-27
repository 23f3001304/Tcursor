# src-tauri/src/export/looks/ink/words/loose/board/rows.rs

The flaps of the board, row by row.

## Face

```rust
pub enum Face {
    Sign(char),
    Letters(Range<usize>),
}
```

What a flap shows when it stands still: a sign of a plain text, or letters of a line that was set.

## Cell

```rust
pub struct Cell {
    pub face: Face,
    // How many columns it takes.
    pub wide: usize,
    level: u8,
}
```

A flap, how many columns it takes, and the direction it is read in.

## blank

```rust
pub fn blank(level: u8) -> Cell
```

An empty flap.

## columns

```rust
pub fn columns(cells: &[Cell]) -> usize
```

How many columns these flaps take.

## words

```rust
fn words(text: &str) -> Vec<(u8, Vec<Cell>)>
```

The flaps of each word. Every letter gets its own, but a word of a script that joins its letters has a wide flap for itself: gaps in it would look like spaces.

## rows

```rust
fn rows(words: &[(u8, Vec<Cell>)], n: usize) -> Vec<Vec<Cell>>
```

Words in rows of at most `n` columns, as they stand from left to right.

## Tiles

```rust
pub struct Tiles {
    // Each row says which of the two texts it is from.
    pub rows: Vec<(Vec<Cell>, usize)>,
    pub columns: usize,
    pub wide: f32,
}
```

The rows with the text each of them is from, the number of columns and the width of a flap.

## tiles

```rust
pub fn tiles(texts: [&str; 2], wide: f32, [w, h]: [f32; 2]) -> Tiles
```

The largest flaps with which all rows fit on the page.

### Behaviors

- `a_joined_word_has_one_tile_on_the_board`
