# src-tauri/src/edit/words/ink.rs

How the letters look: typeface, fill and what lies under them.

## Case

```rust
pub enum Case { Typed, Upper, Lower }
```

## Side

```rust
pub enum Side { Left, Middle, Right }
```

Alignment of the lines.

## Face

```rust
pub struct Face { pub font: String, pub weight: u16, pub width: f32, pub slant: f32, pub round: f32, pub size: f32, pub space: f32, pub leap: f32, pub case: Case, pub side: Side, pub fill: bool, pub block: bool, pub steady: bool }
```

`font` is rounded, classic, typewriter or poster. `size` is the height of a letter's square as a part of the picture's short side. Only rounded is cut to measure: `weight` 1 to 1000, `width` 25 to 151 percent, `slant` up to 10 degrees, `round` 0 to 1 for round ends. `space` is letter spacing, `leap` line height. `fill` makes every line as large as the width allows; `block` stretches letters so all lines are equally long; `steady` keeps a line's length while letters grow wider or heavier.

## Over

```rust
pub enum Over { All, Line, Word, Letter }
```

What a run of colours is laid over.

## Ink

```rust
pub struct Ink { pub tones: Vec<String>, pub angle: f32, pub over: Over, pub flow: f32, pub rim: f32, pub rim_tone: Option<String>, pub hollow: bool, pub shadow: f32, pub glow: f32, pub glow_tone: Option<String>, pub deep: f32, pub deep_tone: Option<String>, pub shine: f32, pub finish: Vec<Finish>, pub stuff: Stuff }
```

`alpha` is the opacity of the letters and `light` their brightness, 0 to 2 with 1 as usual. One to four `tones` run along `angle` (degrees) and travel `flow` rounds a second. `rim`, `shadow`, `glow`, `deep` and `shine` are 0 to 1. `finish` belongs to the style and is always on. `stuff` is the texture formulas.

## WHITE

The usual letter colour, `#fbfaf7`.

## Accent

```rust
pub struct Accent { pub tones: Vec<String>, pub font: Option<String>, pub weight: Option<u16>, pub width: Option<f32>, pub slant: Option<f32>, pub hollow: Option<bool>, pub stuff: Option<Stuff>, pub size: f32 }
```

What differs for words in stars. A missing value follows the rest of the text. `size` is a factor, 1 by default.

## Plate

```rust
pub enum Plate { None, All, Line, Word, Accent, Under, Side }
```

What lies under the words: nothing, one plate, a strip per line or word, a marker behind the starred words, a line below them, or an upright line beside all of it.

## Back

```rust
pub struct Back { pub kind: Plate, pub tone: String, pub alpha: f32, pub round: f32, pub pad: f32 }
```

The plate's colour and shape.
