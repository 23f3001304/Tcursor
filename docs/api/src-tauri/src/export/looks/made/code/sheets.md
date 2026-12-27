# src-tauri/src/export/looks/made/code/sheets.rs

The code of a `sheets` part.

## shown

```rust
pub fn shown(m: &Made, s: &Sheets) -> Of
```

What is really on the sheets. During a change-over there is no window or still of its own, so the picture takes its place. Outside one there is no next clip, so `next` is the picture too.

## sheets

```rust
pub fn sheets(m: &Made, nth: usize, s: &Sheets, read: &ReadPart) -> String
```

The key functions with their defaults, the constants `OF`, `UNDER`, `CELLS`, `WRAP`, `SOFT` and `SPACE`, `sheets.wgsl` and `ink.wgsl`. The number of `OF` is read back by `made::reads_window`.
