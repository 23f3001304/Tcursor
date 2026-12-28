# src-tauri/src/edit/made/word.rs

A word that an effect uses as a shape, such as the one the next clip is seen in.

## LONGEST

```rust
const LONGEST: usize = 16;
```

The most characters of a word. Only the first 18 that have ink are drawn as letters of their own.

## Word

```rust
pub struct Word { pub text: String, pub font: String, pub weight: u16 }
```

`font` and `weight` mean the same as for a free text (`edit/words/ink`). What a change leaves out is "Next", "rounded" and 800.

## Word::tidy

```rust
pub fn tidy(&mut self)
```

One line of at most `LONGEST` characters, and a weight from 1 to 1000.
