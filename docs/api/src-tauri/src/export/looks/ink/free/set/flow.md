# src-tauri/src/export/looks/ink/free/set/flow.rs

Sets lines anew when the weight or width of letters changes while they move.

## Grown

```rust
pub type Grown = [f32; 2];
```

What is added to a letter's weight and width.

## grown

```rust
fn grown(g: &Glyph, [weight, width]: Grown) -> Axes
```

The axes of a letter with the changes, kept inside the font's range.

## made_up

```rust
fn made_up(bits: &[Bit], by: &[Grown]) -> f32
```

The extra width all letters of a line need so that the line keeps its length.

## Set::grown

```rust
pub fn grown(&self, by: &[Grown], side: Side, steady: bool) -> Vec<Bit>
```

The letters with the new cuts and places. With `steady` the line stays as long as it was, else it grows from the side it is aligned to. Only letters with `own` change shape.
