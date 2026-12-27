# src-tauri/src/export/looks/ink/letters/fonts/letter.rs

One letter of a font, its size and its box. All sizes are in ems, from the baseline, y down.

## Glyph

```rust
pub struct Glyph {
    pub file: u8,
    pub id: u32,
    pub cut: Cut,
    pub wide: f32,
    pub ink: [f32; 4],
}
```

The font file, the glyph number in it, the cut of the variable font (`Cut(0)` for others), the advance width and the box of the ink. The files 254 and 255 stand for letters that `made` put together.

## Glyph::empty

```rust
pub fn empty(&self) -> bool
```

Whether there is nothing to draw, as in a space.

## Glyph::font

```rust
pub fn font(&self) -> Option<Cow<'static, FontRef<'static>>>
```

Its font with the cut applied.

## Glyph::wide_in

```rust
pub fn wide_in(&self, a: Axes) -> f32
```

The width it would have in another cut. Its own width for fonts without cuts.

## Glyph::recut

```rust
pub fn recut(&self, a: Axes) -> Glyph
```

The same letter in another cut. The width comes from the exact axes, the ink box from the rounded cut. Unchanged for fonts without cuts.

## known_ink

```rust
fn known_ink(i: usize, id: GlyphId, cut: Cut) -> [f32; 4]
```

The ink box in one cut, kept, because it needs the whole outline. The cache is emptied at 40000 entries.

## upm

```rust
pub fn upm(font: &FontRef) -> f32
```

How many font units are one em.

## ink

```rust
pub fn ink(font: &FontRef, id: GlyphId) -> [f32; 4]
```

The box of a letter's ink in ems, y down.

## glyph

```rust
pub fn glyph(i: usize, c: char, cut: Cut) -> Option<Glyph>
```

Looks a letter up in file `i`. `None` when the font lacks it, its numbers make no sense, or it has no ink and is not white space.

## kern

```rust
pub fn kern(a: &Glyph, b: &Glyph) -> f32
```

How much closer (below zero) two letters stand, at most 0.5 either way. 0 for letters of different fonts or cuts.
