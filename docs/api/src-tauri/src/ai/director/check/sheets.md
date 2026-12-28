# src-tauri/src/ai/director/check/sheets.rs

Walks through a drawing and the drawings that lie in it, so that the checks of `drawn.rs` see all of them as large and as late as they are shown.

## PAGE

```rust
pub const PAGE: [f32; 2]
```

The page on which sizes are measured, 1920 by 1080.

## Sheet

```rust
pub struct Sheet<'a> { pub art: &'a Art, pub k: f32, pub late: f32 }
```

One drawing: how many pixels one of its units is on that page, and how many seconds after the outer one it begins.

## into

```rust
fn into<'a>(s: Sheet<'a>, out: &mut Vec<Sheet<'a>>)
```

Adds a sheet and all below it.

## sheets

```rust
pub fn sheets(art: &Art) -> Vec<Sheet<'_>>
```

All of them, the outer one first.
