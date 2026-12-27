# src-tauri/src/export/looks/ink/free/act/play.rs

Movement written as formulas (`play`). The formulas see the names of `PLAY`: times, the number of the letter, word or line, where it rests, and the pointer and last click as seen from it, in letter heights.

## Hand

```rust
pub struct Hand {
    pub at: [f32; 2],
    pub click: Option<(f32, [f32; 2])>,
    pub picture: [f32; 2],
    pub window: [f32; 4],
}
```

What is around the text, in letter heights from its middle: the pointer, the last click (its time on the text's clock and its place), the size of the picture, and the middle and the size of the window. By default the pointer is far away.

## Hand::from

```rust
pub fn from(&self, [x, y]: [f32; 2], t: f32) -> [f32; 5]
```

Pointer, seconds since the last click and its place, as seen from a place at that time.

## FAR_AWAY

```rust
const FAR_AWAY: f32 = 99.0;
```

The place of a missing pointer or click, and the time since a missing click.

## Part

```rust
type Part = [f32; 11];
```

What a formula knows about one part: number, count, share, chance, rest place, word, line, width, and its number in its word or line with how many are in that.

## within

```rust
fn within(set: &Set, by: By, i: usize) -> (usize, usize)
```

The number of a letter in its word, or of a word in its line, and how many are in that. 0 of 1 for lines and the whole text.

## Playing

```rust
pub struct Playing { .. }
```

One `play` entry with its formulas read and the values of each letter's part.

## Playing::of

```rust
pub fn of(p: &Play, set: &Set, first_word: usize, on: &[bool], place: &[usize]) -> Playing
```

`on` says which letters take part and `place` which part each belongs to. A formula that does not read is left out.

## Playing::onto

```rust
pub fn onto(&self, out: &mut [At], i: usize, t: f32, len: f32, hand: &Hand)
```

Applies the formulas to letter `i` at time `t`. `size`, `wide`, `tall`, `alpha` and `room` multiply, the others are added. Positions, turns, slant, spacing, weight and width are not limited; blur is kept at 0 to 4, dust and wrong at 0 to 1, and anything else, such as boldness, at -1 to 1.
