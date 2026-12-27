# src-tauri/src/export/looks/ink/business/parts/mod.rs

What several of these looks draw.

## QUIET

```rust
pub const QUIET: Rgb = hex(0x4a5872);
```

Small words on a light card.

## from_right

```rust
pub fn from_right(all: &[&Block]) -> bool
```

Whether texts that stand above each other are read from the right. The first one that has words decides, so that all of them begin on one side.

## up

```rust
pub fn up(pen: &mut Pen, b: &Block, at: P2, c: impl Into<Paint>, p: impl Fn(usize) -> f32)
```

Lines that rise out of their own place; `p` says how far each of them is, 0 to 1.

## inside

```rust
pub fn inside(
    pen: &mut Pen,
    b: &Block,
    [x, y]: P2,
    c: impl Into<Paint>,
    p: impl Fn(usize) -> f32,
    card: [f32; 4],
)
```

The same on a card that is still growing: nothing shows beyond its edges.

## tick

```rust
pub fn tick(pen: &mut Pen, [x, y]: P2, r: f32, p: f32, c: Rgb)
```

A tick in a filled circle. The tick is drawn after the circle has come.
