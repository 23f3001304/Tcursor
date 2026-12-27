# src-tauri/src/export/looks/ink/letters/text/flow.rs

Turns shaped letters into words. A look sets its words again in every frame, so the result is remembered.

## known

```rust
pub fn known(style: Style, words: &str) -> Text
```

The words, shaped at the first call. The texts used last are kept.

## shaped

```rust
fn shaped(style: Style, words: &str) -> Text
```

Builds the words from the runs of `shape::Flow`.

## set

```rust
fn set(&mut self, glyph: Glyph, wide: f32, strung: bool, add: &mut super::Add)
```

Adds a shaped letter to the word that grows. The space after every letter is left out in scripts that hang together.

## mirror

```rust
fn mirror(&mut self, word: usize)
```

Moves the letters of a word that runs to the left, so that the first one stands at its right end.

## hang

```rust
fn hang(&mut self, word: usize)
```

Finds the letters that touch each other and makes pieces of them.

## hangs

```rust
fn hangs(&self, letter: usize) -> bool
```

Whether a letter touches the one before it.

## piece

```rust
fn piece(&mut self, letters: Range<usize>)
```

Makes one piece of these letters. A very wide one stays in letters, since it would not fit into the atlas.

## measure

```rust
fn measure(&mut self)
```

How far marks go up and down, and the room between the lines that they need.
