# src-tauri/src/ai/director/check/drawn.rs

What goes wrong with graphics: on too short to be read, letters too small, and two that fill the picture at once. Looks for the whole video are not checked.

## PAGE

The picture that sizes are measured on, 1920 by 1080.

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

How many words and marks there are: words of texts and of up to 12 rows of each table, and up to 8 marks for each chart. A chart over time counts as 2.

## there

```rust
fn there(art: &Art) -> f32
```

The second at which the last part has come.

## too_short

```rust
pub fn too_short(doc: &EditDoc, clock: &Clock) -> Vec<String>
```

Graphics that are on, in the finished video, for less than the time to come and rest, or to read what is in them, which counts for at most 12 s.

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
