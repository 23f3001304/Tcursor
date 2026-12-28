# src-tauri/src/export/looks/ink/art/live/along.rs

Formulas that are worked out at many places along a line or a text.

## U

```rust
const U: usize = NAMES.len();
```

Which of the names is the place along something.

## Along

```rust
pub struct Along<'a> { .. }
```

A formula of a line or a text with all it knows but for the place. `at(u)` works it out at one place, from 0 to 1.

## Live::along_it

```rust
pub fn along_it(&self, formula: &str) -> Option<Along<'a>>
```

A formula that is worked out at many places, read once for all of them.

## Live::along

```rust
pub fn along(&self, n: &Num, u: f32) -> f32
```

The same at a place along a line or a text, from 0 to 1, which its formula knows as `u`.
