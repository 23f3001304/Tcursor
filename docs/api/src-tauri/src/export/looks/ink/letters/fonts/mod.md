# src-tauri/src/export/looks/ink/letters/fonts/mod.rs

Which font a letter comes from. The four choices are Google Sans Flex (bundled), Georgia, Consolas and Impact. Free text can also use Google Sans Flex as a variable font in any cut. A letter that the chosen font does not have is taken from the first font in the list that has it, so names in other scripts are drawn too. `files` lists the font files, `letter` holds `Glyph`, `cut` the cuts of the variable font, `colr` reads the colours of emoji and `made` puts several glyphs together into one letter. `drawn` and `pictured` let outlines and whole pictures go the same way as letters.

Each font file is read once, when it is first needed. A font that is missing on a computer is skipped; the bundled ones are always there.

The fonts at the end of the list are for Myanmar, Tibetan, Mongolian, Syriac and the Indian scripts. They come last so that all other letters are still found where they were.

## drawn

Drawn outlines as letters. See `drawn.md`.

## pictured

Whole pictures as letters. See `pictured.md`.

## Font

```rust
pub enum Font {
    Rounded,
    Classic,
    Typewriter,
    Poster,
    Italic,
    Hand,
    Flex(Cut),
}
```

The four fonts a user can choose in a look, an italic and a hand for drawings and free text, and the variable font in one cut.

## FONTS

```rust
pub const FONTS: [Font; 4] = [Font::Rounded, Font::Classic, Font::Typewriter, Font::Poster];
```

The fonts in the order of the setting `font` in the catalogue.

## Face

```rust
pub struct Face {
    first: usize,
    // How far the baseline lies below the middle of a line, in ems.
    pub drop: f32,
    known: Mutex<HashMap<char, Option<Glyph>>>,
}
```

A set of letters in one font and weight, with everything it has looked up so far. `drop` is how far the baseline lies below the middle of a line, so that text looks centred: halfway between capital and small letters.

## first

```rust
fn first(font: Font, heavy: bool) -> usize
```

The font file a font starts with.

## help

```rust
fn help(c: char) -> impl Iterator<Item = usize>
```

The helper fonts whose range holds the letter. The variable fonts are not helpers.

## Face::glyph

```rust
pub fn glyph(&self, c: char) -> Option<Glyph>
```

The letter from this face (the variable font also tries its extension), else from the first helper that has it. The answer is remembered.

## shapes

```rust
pub fn shapes(&self, c: char) -> Option<usize>
```

The first font of Windows that has this letter. Only those can be shaped, since the glyph numbers must fit the file.

## face

```rust
pub fn face(font: Font, weight: u16) -> &'static Face
```

The face for a font and a weight. From 600 on the heavy one. A `Flex` font ignores the weight, since its cut says it.

## flex

```rust
fn flex(cut: Cut) -> &'static Face
```

The face of one cut of the variable font, made once and kept for the life of the app. Only cuts that texts rest in get a face; letters in motion use `Glyph::recut`.

## bold

```rust
pub fn bold() -> Option<&'static ab_glyph::FontRef<'static>>
```

The heavy Inter, for drawings outside of the film.
