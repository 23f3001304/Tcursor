# src-tauri/src/export/looks/ink/art/draw/words/typing.rs

Letters that are typed one after the other, and the caret behind them.

## there

```rust
pub fn there(all: &Laid, much: f32) -> usize
```

How many letters are there when `much` of the time has gone by, from 0 to 1. Nobody types evenly: some letters take longer than others, and a new word takes a moment more. The same text is always typed the same way.

## next

```rust
pub fn next(all: &Laid, typed: usize) -> Option<[f32; 3]>
```

Where the caret stands after so many letters: its left, the middle of its line and the size of the letters. `None` for a text without letters.
