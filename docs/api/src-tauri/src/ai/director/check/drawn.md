# src-tauri/src/ai/director/check/drawn.rs

What goes wrong with graphics: on too short to be read, standing still for so long that they look like a slide, letters too small, and two that fill the picture at once. Looks for the whole video are not checked.

## LEAST

```rust
const LEAST: f32 = 20.0;
```

The smallest letters, in pixels of that picture, that are read on a phone or in a small player.

## RESTS

```rust
const RESTS: f32 = 1.6;
```

The seconds a drawing should stand after the last of it has come.

## FINE

```rust
const FINE: f32 = 58.0;
```

Letters smaller than this many pixels of the page are the writing of an interface or a small note. Three of those words count as one.

## PER_WORD

```rust
const PER_WORD: f32 = 0.3;
```

Seconds to read a word.

## PER_MARK

```rust
const PER_MARK: f32 = 0.4;
```

Seconds to take in a mark of a chart or a counting number.

## FINE

```rust
const FINE: f32 = 0.026;
```

Letters lower than this share of the sheet's shorter side are the line with the source, which nobody reads while a film runs.

## SLIDE

```rust
const SLIDE: f32 = 4.5;
```

The seconds after which a drawing without any movement looks like a slide.

## drawings

The graphics of the edit with their art.

## over_time

A line or area chart with one number in each row. Its rows are periods along an axis.

## plain

The words of a text without what stands in braces.

## load

```rust
fn load(art: &Art) -> (usize, usize)
```

How many words and marks there are, over all sheets: words of texts, but for the small print, and of up to 12 rows of each table, and up to 8 marks for each chart. The same text in two parts is read once: something that is typed and then sent. Small writing is looked at and not read word by word. A chart over time counts as 2. In a chart with a `focus` only the names of those rows are read.

## load_of

```rust
fn load_of(&Sheet { art, k, .. }: &Sheet) -> (usize, usize)
```

The words and marks of one sheet, without the drawings in it.

## there

```rust
fn there(art: &Art) -> f32
```

The second at which the last part has come. A felt pen that runs over words counts as something that comes.

## there_of

```rust
fn there_of(art: &Art) -> f32
```

The same for one sheet.

## too_short

```rust
pub fn too_short(doc: &EditDoc, clock: &Clock) -> Vec<String>
```

Graphics that are on, in the finished video, for less than the time to come and rest, or to read what is in them, which counts for at most 12 s.

## settled

```rust
pub fn settled(art: &Art) -> Option<f32>
```

When nothing moves in it any more: the last arrival, the last flight of its camera and the last key of its numbers. `None` for one that goes on moving: a formula with the time in it, a race, a stage with depth, and pictures, which may be moving ones.

## settled_of

```rust
fn settled_of(art: &Art) -> Option<f32>
```

The same for one sheet.

## too_long

```rust
pub fn too_long(doc: &EditDoc, clock: &Clock) -> Vec<String>
```

Names each drawing that hides the recording and stands still for longer than `SLIDE`. One that lies beside the recording may stand, because the recording goes on.

## too_small

```rust
pub fn too_small(doc: &EditDoc) -> Vec<String>
```

`words` parts with a fixed `size` below `LEAST` on the finished picture. Scales of groups are not counted.

## two_at_once

```rust
pub fn two_at_once(doc: &EditDoc, clock: &Clock) -> Vec<String>
```

Two graphics that both cover the picture with a ground while one is on top of the other for more than 80 ms.
