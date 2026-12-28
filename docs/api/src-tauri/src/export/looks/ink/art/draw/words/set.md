# src-tauri/src/export/looks/ink/art/draw/words/set.rs

Where the letters of a text stand, in one kind of letters.

## ROWS

```rust
const ROWS: usize = 12;
```

The most lines a text is broken into.

## AIR

```rust
const AIR: f32 = 0.22;
```

The least space between two words, in ems, when their font has that much.

## apart

Letters set close must not pull their words together, or a line reads as one long word.

## Line

```rust
pub struct Line<'a> { pub text: &'a str, pub style: Style, pub size: f32, pub side: Side, pub wide: Option<f32>, pub high: Option<f32> }
```

Words with the room they have, in the units of the drawing. Without `high` they take what they need.

## Put

```rust
pub struct Put { pub block: Block, pub at: [f32; 2], pub star: bool, pub words: Vec<(usize, Range<usize>)> }
```

Words of one kind of letters. `at` is where the block's anchor lies, `star` says whether they stood in stars, and `words` are the letters of each word with its number in the whole text.

## Laid

```rust
pub struct Laid { pub all: Vec<Put>, pub k: f32 }
```

All words of a text around 0, 0, which is the left, middle or right of their lines and the middle of their height. They are `k` times as large as in the drawing.

## Laid::words

```rust
pub fn words(&self) -> usize
```

How many words there are.

## Laid::wide

```rust
pub fn wide(&self) -> f32
```

How wide all of it is, in units of the drawing.

## parted

```rust
fn parted(b: &Block, from: usize) -> Vec<(usize, Range<usize>)>
```

The letters of each word of a block, counted on from `from`.

## one

```rust
fn one(w: &Line, text: &str, size: f32, k: f32) -> Block
```

One typed line in its room. Another line comes before smaller letters, so that texts side by side keep one size.

## laid

```rust
pub fn laid(w: &Line, k: f32) -> Laid
```

All typed lines under each other. They share one size, the smallest that any of them needs.

## wide

How wide words are at a size.
