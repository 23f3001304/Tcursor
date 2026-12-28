# src-tauri/src/export/looks/ink/art/chart/whole/labels.rs

What stands beside a part of a whole: its number large, its name under it.

## BIG

How large the number is beside the size of the letters.

## high

How much height both take together.

## wide_of

```rust
pub fn wide_of(s: &Sheet, i: usize) -> f32
```

How wide the one of row `i` is.

## label

```rust
pub fn label(pen: &mut Pen, s: &Sheet, i: usize, at: [f32; 2], side: Side, room: f32)
```

Writes one of them. `at` is the middle of their height, `room` the most the name may take.
