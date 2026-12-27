# src-tauri/src/export/looks/ink/letters/text/order.rs

The order in which words stand on a line.

## order

```rust
pub fn order(levels: &[u8]) -> Vec<usize>
```

Rule L2 of Unicode's bidirectional algorithm: turns around whatever runs the other way, the deepest parts first. Gives the numbers from left to right.

## places

```rust
pub fn places(&self, on: Range<usize>, mut x: f32, size: f32) -> Vec<f32>
```

Where the words of a line start when its left end is at `x`. The spaces between them have a direction too.

## runs_back

```rust
pub fn runs_back(&self, word: usize) -> bool
```

Whether the letters of a word are read from the right.

## held

```rust
pub fn held(&self, word: usize) -> (usize, f32)
```

A word with everything that is tied to it: how far it goes and how wide it is.

## turn

```rust
pub fn turn(&self, word: usize) -> usize
```

Which word this is when only those count that stand between spaces.
