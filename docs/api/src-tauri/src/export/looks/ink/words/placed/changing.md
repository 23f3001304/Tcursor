# src-tauri/src/export/looks/ink/words/placed/changing.rs

`changing-word`: a sentence whose last word changes.

## Set

```rust
struct Set {
    head: Block,
    list: Vec<Block>,
    beside: bool,
}
```

The sentence and all words of the list.

## set

```rust
fn set(pen: &mut Pen, n: &Now, size: f32) -> Set
```

One line when that leaves the words large enough, else the changing word gets a line of its own.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

The sentence and the word that is on. The box around it grows and shrinks with the words, and is taller for scripts with high marks. When the sentence is read from the right, the word stands at its left. The list may use Arabic commas.

## turn

```rust
fn turn(n: &Now, words: usize) -> (usize, f32)
```

Which word is on, and how far it has come. In a long block the list starts again.
