# src-tauri/src/export/looks/ink/words/said/spoken.rs

`spoken-words`: captions that light up the word being spoken. The user's own words come first and are spread over the block; else it shows what is said in the recording; with neither, nothing is drawn.

## words

```rust
fn words<'a>(n: &Now<'a>) -> Cow<'a, [Spoken]>
```

The words with their times.

## ends

```rust
fn ends(w: &str) -> bool
```

Whether a sentence ends with this word.

## run

```rust
fn run(all: &[Spoken], i: usize) -> Range<usize>
```

The words that belong together: from one pause, or one full stop, to the next.

## Row

```rust
struct Row {
    words: Range<usize>,
    from: f32,
    to: f32,
    // Whether the lines before and after it follow at once.
    joined: [bool; 2],
}
```

One line of words, when it is on, and whether other lines follow at once.

## row

```rust
fn row(all: &[Spoken], t: f32, s: Style, most: f32) -> Option<Row>
```

The line that is on at this moment. Lines are filled from the start of their run, so a line never changes while it is read.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

The line in one of three styles: on a dark bar, with a box behind the word, or with a larger word. Letters without a bar get a dark rim, which can be read on any picture. The atlas holds all plain letters of the block, and the shaped words of one sentence at a time.

## spans

```rust
fn spans(b: &Block, words: &[&str]) -> Vec<Range<usize>>
```

Which letters belong to each spoken word. A word can have several parts, as when two directions meet in it.

## word

```rust
fn word(pen: &mut Pen, b: &Block, on: Range<usize>, [x, y]: [f32; 2], k: f32, e: Edge, c: Rgb)
```

The letters of one word, larger by `k`.
