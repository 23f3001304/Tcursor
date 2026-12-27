# src-tauri/src/export/looks/ink/free/act/play.rs

Movement written as formulas (`play`). The formulas see the names of `PLAY`: times, the number of the letter, word or line, where it rests, and the pointer and last click as seen from it, in letter heights.

## Hand

```rust
pub struct Hand {
    pub at: [f32; 2],
    pub click: Option<(f32, [f32; 2])>,
}
```

The pointer and the last click (its time on the text's clock and its place), in letter heights from the middle of the text. By default the pointer is far away.

## FAR_AWAY

```rust
const FAR_AWAY: f32 = 99.0;
```

The place of a missing pointer or click, and the time since a missing click.

## Part

```rust
type Part = [f32; 8];
```

What a formula knows about one part: number, count, share, chance, rest place, word and line.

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

Applies the formulas to letter `i` at time `t`. `size`, `wide`, `tall` and `alpha` multiply, the others are added. Positions, turns, slant, spacing, weight and width are not limited; blur is kept at 0 to 4, dust and wrong at 0 to 1, and anything else, such as boldness, at -1 to 1.
