# src-tauri/src/edit/art/shape/signs.rs

Takes a path string apart into letters, numbers and switches.

## Words

```rust
pub struct Words<'a> { pub rest: &'a str }
```

What is left to read.

## Words::skip

Skips space and commas.

## Words::letter

The next letter, if a letter is next.

## Words::more

Whether a number is next.

## Words::number

```rust
pub fn number(&mut self) -> Result<f32, String>
```

The next number. Numbers may stand without space between them, as in `.5.5` or `10-20`.

## Words::switch

A `0` or `1` of an arc, which may stand without space after it.
