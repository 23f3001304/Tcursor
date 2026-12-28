# src-tauri/src/export/fx/caption/lit.rs

The colour of the spoken word. `src/editor/stage/fx/captionLit.ts` is the same for the preview; both tests hold the same table.

## ENOUGH

```rust
const ENOUGH: f32 = 4.5;
```

The contrast that small text needs (WCAG AA).

## STEPS

```rust
const STEPS: u32 = 10;
```

The accent colour goes to `WAY` in this many steps.

## WAY

```rust
const WAY: f32 = 0.5;
```

How far it may go to white or black. Further on it would look like the other words.

## bright

```rust
fn bright(c: [u8; 3]) -> f32
```

The relative luminance of a colour, 0 to 1.

## contrast

```rust
fn contrast(a: [u8; 3], b: [u8; 3]) -> f32
```

The contrast of two colours, 1 to 21.

## blend

```rust
fn blend(a: [u8; 3], b: u8, k: f32) -> [u8; 3]
```

`a` with the share `k` of the grey `b` in it, in whole steps, so that the preview comes to the same colour.

## lit

```rust
pub(super) fn lit(style: &CaptionStyle, accent: [u8; 3]) -> [u8; 3]
```

A picked colour stays as it is, and so does the accent without a box. On a box the accent gets lighter or darker until it has the contrast `ENOUGH` or is `WAY` there. The picture under a see-through box is not known, so it is taken to be white under a dark box and black under a light one.
