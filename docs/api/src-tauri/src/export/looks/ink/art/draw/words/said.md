# src-tauri/src/export/looks/ink/art/draw/words/said.rs

What a text of a drawing says at one moment. Braces are filled for every frame:

- `{name}`, `{note}`: the copy's row.
- `{0>128}`: a number counting from 0 to 128. It is written with the digits of whichever side has more, at most 4.
- `{formula}` and `{formula:digits}`: any formula, such as `{v * grow:0}`. Without digits, none for a whole number and one else.
- `{1962>2026:plain}` and `{formula:plain}`: without a comma for the thousands, as in a year.

## number

```rust
pub fn number(v: f32, digits: usize) -> String
```

A number with a comma for every thousand, such as `12,345.7`. A value that rounds to zero has no minus.

## digits

The digits after the point of a written number, at most 4.

## styled

```rust
fn styled(v: f32, how: &str, usual: usize) -> String
```

A number as the text behind the colon wants it: `plain`, a count of digits, or `usual` digits.

## said

```rust
pub fn said(text: &str, l: &Live) -> String
```

A text with its braces filled. A brace that is not closed stays as written.

## counted

How far a number has counted, eased out.
