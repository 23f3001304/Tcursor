# src-tauri/src/export/looks/ink/letters/shape/windows/mod.rs

Shapes letters with DirectWrite. Only its text analysis is used: the outlines come from the same font files as those of all other letters, so the glyph numbers fit.

Every error gives `None`, and the letters are then placed as plain text.

## Cluster

```rust
pub struct Cluster {
    pub on: Range<usize>,
    pub glyphs: Vec<(u16, [f32; 2])>,
    pub wide: f32,
}
```

Glyphs that DirectWrite keeps together: which part of the text they are, and their places in ems from the left end of the baseline, y down.

## Desk

```rust
struct Desk {
    factory: IDWriteFactory,
    by: IDWriteTextAnalyzer,
    faces: HashMap<usize, Option<IDWriteFontFace>>,
}
```

The analyser and the fonts it has opened.

## with

```rust
fn with<T>(run: impl FnOnce(&mut Desk) -> Option<T>) -> Option<T>
```

Runs something with the desk, one caller at a time.

## analyse

```rust
pub fn analyse(text: &[u16], back: bool) -> Option<Vec<Unit>>
```

Script, direction and line breaks of every UTF-16 unit of a text.

## open

```rust
fn open(factory: &IDWriteFactory, file: usize) -> Option<IDWriteFontFace>
```

Opens the file of a font for DirectWrite.

## shape

```rust
pub fn shape(file: usize, text: &[u16], unit: &Unit, back: bool) -> Option<Vec<Cluster>>
```

The glyphs of a stretch in one script, one font and one direction.

## run

```rust
fn run(
    by: &IDWriteTextAnalyzer,
    face: &IDWriteFontFace,
    text: &[u16],
    script: &DWRITE_SCRIPT_ANALYSIS,
    back: BOOL,
) -> Option<Vec<Cluster>>
```

Asks for the glyphs and then for their places, and sorts them into clusters.
