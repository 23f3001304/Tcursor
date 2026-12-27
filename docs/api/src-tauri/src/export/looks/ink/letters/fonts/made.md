# src-tauri/src/export/looks/ink/letters/fonts/made.rs

Letters that are put together from several glyphs: an accent over its letter, a whole joined word, an emoji. They have a number like any other letter, so the atlas and the pen treat them the same.

## Part

```rust
pub struct Part {
    pub file: u8,
    pub id: u16,
    pub x: f32,
    pub y: f32,
    pub k: f32,
}
```

A glyph of a font inside of such a letter: where its baseline starts and how large it is, in ems.

## right

```rust
pub fn right(self, x: f32) -> Part
```

The same part, moved to the right.

## outlines

```rust
pub fn outlines(&self) -> Vec<u16>
```

The outlines it is made of. An emoji has one for each of its layers.

## join

```rust
fn join(parts: &[Part], wide: f32, as_file: u8) -> Glyph
```

Gives the parts a number. The same parts always have the same number while the app runs, and the numbers of the atlases follow from it.

## joined

```rust
pub fn joined(parts: &[Part], wide: f32) -> Glyph
```

Several letters as one, drawn with one outline around all of them.

## picture

```rust
pub fn picture(parts: &[Part], wide: f32) -> Glyph
```

An emoji that keeps its own colours.

## made

```rust
pub fn made(&self) -> bool
```

Whether a letter is put together.

## coloured

```rust
pub fn coloured(&self) -> bool
```

Whether it has colours of its own: an emoji or a whole picture.

## parts

```rust
pub fn parts(&self) -> Arc<[Part]>
```

What it is made of. A plain letter is one part of itself.

### Behaviors

- `letters_put_together_are_known_by_what_they_are_made_of`
