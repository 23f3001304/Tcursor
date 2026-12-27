# src-tauri/src/export/looks/ink/letters/fonts/drawn.rs

An outline that was drawn, handled like a letter, so that shapes go through the atlas and the pen as letters do.

## Edges

```rust
pub type Edges = Arc<Vec<[P; 2]>>;
```

Straight pieces, in ems.

## DRAWN

```rust
pub const DRAWN: u8 = 253;
```

Stands in place of a font's number.

## Kept

The outlines in a newer and an older half.

## HALF

```rust
const HALF: usize = 3000;
```

When the newer half holds more, it becomes the older one and the old one is forgotten.

## number

A hash of the pieces.

## drawn

```rust
pub fn drawn(edges: Vec<[P; 2]>) -> Glyph
```

The glyph of an outline. INVARIANT: its number follows from its shape alone, so the numbers of the atlases do too. A forgotten outline is known again when it is drawn the next time.

## edges_of

The pieces of a number.
