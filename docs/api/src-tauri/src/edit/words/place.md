# src-tauri/src/edit/words/place.rs

Where the text stands and what the picture does behind it.

## Path

```rust
pub enum Path { Straight, Arc, Circle, Wave }
```

The line the letters stand on.

## Hold

```rust
pub enum Hold { Picture, Window }
```

`picture` stands still; `window` lies on the recorded window and moves with it when the picture zooms.

## Spot

```rust
pub struct Spot { pub at: [f32; 2], pub wide: f32, pub turn: f32, pub lean: [f32; 2], pub path: Path, pub bend: f32, pub hold: Hold }
```

`at` is the middle of the text and `wide` the most of the width it may take, both in parts of the picture. `turn` and `lean` (over its top, around its side) are degrees; `bend` is the strength of the path.

## Show

```rust
pub enum Show { Together, Word, Line }
```

All at once, or one word or line after the other in the same place.

## Behind

```rust
pub struct Behind { pub dark: f32, pub soft: f32, pub back: f32, pub tone: Option<String>, pub much: f32, pub light: Option<f32> }
```

The picture darkens, blurs and steps back (all 0 to 1). With `tone` it gives way to a flat ground of that colour, of which `much` (1 by default) shows; at 0 the picture stays as it is. `light` is how strong the lamp on that ground is: 0 is one flat colour, and nothing said means 1 for the colour `ground` and 0 for every other.

## Behind::hides

```rust
pub fn hides(&self) -> bool
```

A flat ground covers all of the picture, so nothing behind it has to be drawn dark or soft.
