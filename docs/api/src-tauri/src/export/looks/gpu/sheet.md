# src-tauri/src/export/looks/gpu/sheet.rs

Draws the words and shapes of a step onto a clear sheet, which the step's shader lays over the picture.

## Chain::write

```rust
pub(super) fn write(&mut self, enc: &mut CommandEncoder, ink: &Ink, at: usize, small: bool) -> Option<Reg>
```

Returns the sheet with the quads on it. With `small` its smaller copies are built too, for a pass that needs to know what lies around a point. The same sheet is used again for the next step.

## clear

```rust
fn clear<'e>(enc: &'e mut CommandEncoder, on: &TextureView) -> RenderPass<'e>
```

A pass that begins with nothing on it.

## Chain::smear

```rust
fn smear(&mut self, enc: &mut CommandEncoder, shots: &[usize], sheet: &Reg, draw: &dyn Fn(&mut CommandEncoder, usize, usize))
```

The mean of all pictures of a movement. INVARIANT: they are added up in a format with fractions, and what was full in all of them ends exactly full (`fs_mean`), or the recording would show through a page that moves.

## Chain::letters

```rust
fn letters(&mut self, a: &Atlas)
```

Uploads the letter atlas, and the picture of its emoji if there is one, only when its id has changed. The emoji are bound where other passes have the pointer.
