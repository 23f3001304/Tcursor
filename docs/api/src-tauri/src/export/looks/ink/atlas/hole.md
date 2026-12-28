# src-tauri/src/export/looks/ink/atlas/hole.rs

Finds the opening of a letter that a camera can fly through, or the dot of an i.

## EM

```rust
const EM: f32 = 96.0;
```

How many pixels an em has while a letter is searched.

## DOT

```rust
const DOT: std::ops::Range<f32> = 0.6..1.7;
```

How wide a dot is for its height.

## Hole

```rust
pub struct Hole { pub at: [f32; 4], pub room: f32, pub ink: bool }
```

`at` is its box in ems from the start of the baseline. `room` says how large a circle in it is, so that the best one of a word can be found. `ink` is true for a dot.

## spots

```rust
fn spots(full: &[bool], size: [usize; 2]) -> Vec<Spot>
```

Everything in one piece: the ink and the paper of a letter. Paper that touches the rim lies around the letter and is no opening.

## hole

```rust
pub fn hole(g: &Glyph) -> Option<Hole>
```

The one with the most room, or `None` for a letter without any, such as an L.

### Behaviours

- `the_opening_of_a_letter_or_its_dot_is_found`
