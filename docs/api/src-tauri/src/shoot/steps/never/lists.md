# src-tauri/src/shoot/steps/never/lists.rs

The words the rules look for, in several languages. They stand in `words.txt`, one part for each kind of deed.

## WORDS

```rust
const WORDS: &str = include_str!("words.txt");
```

The text of that file.

## list

```rust
pub fn list(name: &str) -> &'static [&'static str]
```

One part of it.

## plain

```rust
pub fn plain(text: &str) -> String
```

Small letters and digits with one space between words and without accents, so that names can be compared.

## has

```rust
pub fn has(text: &str, words: &str) -> bool
```

Whether these words stand in the text as whole words.

## any

```rust
pub fn any(text: &str, name: &str) -> bool
```

Whether one of the list stands in the text.

## first

```rust
pub fn first(text: &str, name: &str) -> bool
```

Whether a text begins with one of a part, so that "Delete this plan" counts as deleting.
