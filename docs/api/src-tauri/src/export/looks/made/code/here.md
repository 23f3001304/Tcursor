# src-tauri/src/export/looks/made/code/here.rs

The `Here` struct of a written effect: one `f32` field for every name its formulas can ask for, and the functions that fill it.

## WINDOW

```rust
const WINDOW: [&str; 4] = ["wx", "wy", "edge", "win_edge"];
```

Names that need the place on the window to be worked out.

## names

```rust
fn names(all: &[String]) -> Vec<&str>
```

The strings as slices, for the formula writer.

## here

```rust
pub fn here(m: &Made, read: &ReadPart) -> String
```

Writes `struct Here`, `every(i)`, `begin()` (frame values and knobs), a function `s_<name>` for each step, `early` and `later` (steps that need no colour, then steps that do) and the constants `ON_WINDOW` and `NEAR`. Only the values of `EVERY` and `WORD` that are used are filled. Steps keep the order in which they were read, since a step knows only the ones before it.
