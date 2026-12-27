# src-tauri/src/export/looks/ink/art/area.rs

## T

The second a drawing is measured at, late enough that keys and formulas that lead in are over.

## LEN

The length of the block that goes with `T`.

## area

```rust
pub fn area(art: &Art, page: [f32; 2]) -> [f32; 4]
```

The box around the parts at rest, as left, top, right, bottom from 0 to 1 of the page, or of the window when it lies on that. Links are left out, copies are counted. Coming, going, turning and scale are not. A drawing with no size counts as its whole sheet. Room for captions is not taken into account.
