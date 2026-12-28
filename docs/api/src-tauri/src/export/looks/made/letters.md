# src-tauri/src/export/looks/made/letters.rs

The word of a written effect (`Made::word`), set once and drawn on a sheet of ink as large as the picture. Every letter has a field of its own there and is stretched over it. That way a formula can take any letter at any size (`letter_at`), and the word itself (`word`) is put together from the same fields, so that it stays sharp while the camera flies into it. The shader side is `code/letters.wgsl`.

## APART

The space around a letter in its field, in pixels. It must be the same as `L_APART` in the shader.

## FILLS

How much of the picture the word fills when it just stands there, across and down.

## Laid

```rust
pub struct Laid { .. }
```

The word with the box of every letter, its largest hole and the widest place in its ink, all in picture heights from the middle.

## lay

```rust
fn lay(word: &Word, out: [f32; 2]) -> Laid
```

Sets the word on one line, in the middle of the picture. At most 18 letters. The hole of a word without one is its largest dot, or else the widest place of its ink.

## laid

```rust
pub fn laid(m: &Made, out: [f32; 2]) -> Option<Arc<Laid>>
```

The word of an effect for a size of the picture in pixels, kept after the first call (12 at most, then all are forgotten). `None` without a word.

## Laid::sheet

```rust
pub fn sheet(&self, page: Page) -> Ink
```

The letters in their fields, ready to be drawn.

## Laid::about

```rust
pub fn about(&self, all: &mut [f32])
```

Makes the box of the word the chosen area (`ax`, `ay`, `aw`, `ah`). `all` holds the values of `EVERY`.

## Laid::tell

```rust
pub fn tell(&self, u: &mut U) -> [f32; WORD.len()]
```

Writes the fields, the hole, the widest place and the boxes for the shader, and gives back the values of `WORD` in their order.

### Behaviours

- `a_word_lies_in_the_middle_and_fits_every_picture`
- `the_hole_is_that_of_the_roundest_letter`
- `a_word_without_letters_draws_nothing`
