# src-tauri/src/ai/director/eyes/sheet.rs

Several pictures as one JPEG, each with its label above it. One picture of nine moments costs as much as one of a single moment.

## LONG_EDGE

No picture is wider or higher than this. The service takes no larger ones once a conversation holds more than twenty.

## Cell

A picture and its label.

## crop

```rust
pub fn crop(f: &Frame, part: [f32; 4]) -> Frame
```

A part of a picture, given as `[x, y, width, height]` from 0 to 1. At least one pixel is left.

## scaled

A picture in another size.

## columns

How many pictures stand side by side, by their number and whether they are wide.

## sheet

```rust
pub fn sheet(cells: Vec<Cell>, strip: bool) -> Result<Vec<u8>, String>
```

Lays the pictures out and packs them. `strip` is for judging movement: upright pictures in one row, wide ones three to a row. The labels stand above the pictures so that they never cover what the AI wants to see.

## jpeg

```rust
pub fn jpeg(f: &Frame) -> Result<Vec<u8>, String>
```

A picture, packed.

## under

```rust
pub fn under(a: Frame, b: Frame) -> Result<Frame, String>
```

The second picture as large as the first one, below it, or beside it when they stand upright.
