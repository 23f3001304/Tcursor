# src-tauri/src/export/looks/ink/free/set/block.rs

Block setting: every line as long as the others, mostly by changing the width of the letters.

## cut

```rust
pub(super) fn cut(line: &[Run], w: &Words, wide: f32) -> Words
```

A copy of the recipe with the font width at which this line, at the wanted size, is `wide` long, within the width range of the font. It is found by bisection.

## Typed::long

```rust
fn long(&self, space: f32) -> f32
```

The length of the line without a break, in ems.

## fitted

```rust
pub(super) fn fitted(all: &[Typed], f: &Face, wide: f32) -> Vec<Fit>
```

One unbroken line each, with the letter size that makes up what the width could not.
