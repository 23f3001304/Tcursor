# src-tauri/src/export/looks/gpu/sheet.rs

Draws the words and shapes of a step onto a clear sheet, which the step's shader lays over the picture.

## Chain::write

```rust
pub(super) fn write(&mut self, enc: &mut CommandEncoder, ink: &Ink, at: usize, small: bool) -> Option<Reg>
```

Returns the sheet with the quads on it. With `small` its smaller copies are built too, for a pass that needs to know what lies around a point. The same sheet is used again for the next step.

## Chain::letters

```rust
fn letters(&mut self, a: &Atlas)
```

Uploads the letter atlas, and the picture of its emoji if there is one, only when its id has changed. The emoji are bound where other passes have the pointer.
