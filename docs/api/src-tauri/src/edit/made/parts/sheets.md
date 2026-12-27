# src-tauri/src/edit/made/parts/sheets.rs

The part made of flat or bending sheets in space, seen by a camera.

## Of

```rust
pub enum Of { Window, Picture, Next, Stills, Words, Tones }
```

What is on the sheets: the window as it plays, the picture so far, the next clip in a cut, the picked stills, the words of the text, or only the tones.

## Under

```rust
pub enum Under { Picture, Next, Tone }
```

What is behind the sheets.

## Sheets

```rust
pub struct Sheets { pub with: String, pub of: Of, pub under: Under, pub many: u32, pub cells: [u32; 2], /* formulas */ pub wrap: bool, pub glass: bool, pub eye: f32 }
```

`many` sheets, each a grid of `cells` (across, down); many cells let a sheet bend.

- `wide`, `high`: sheet size.
- `x`, `y`, `z`: where each corner is, from the middle, z away from the viewer.
- `pu`, `pv`: which part of the picture lies there, 0 to 1; `wrap` repeats beyond 1.
- `red` to `glow`, `show`, `blur`: as for pixels, per point of a sheet. `show` leaves holes.
- `turn_x`, `turn_y`, `turn_z` (degrees), `move_x`, `move_y`, `move_z`, `grow`: the camera and scale.
- `lit`, `gloss`, `shadow`: light and shade, shine, and the shadow on the wall.
- `glass`: sheets lie over each other in order and can be seen through.
- `eye`: how wide the camera sees. Default 30.

## Sheets::places

The corner formulas: `x`, `y`, `z`, `pu`, `pv`.

## Sheets::colours

The point formulas: `blur` (a place formula) and the colour ones.

## Sheets::frame

```rust
pub fn frame(&self) -> [Given<'_>; 13]
```

The formulas worked out once for a frame. INVARIANT: `export/looks/made/values.rs` reads them in this order.

## Sheets::corners

Vertices of one sheet: six per cell (two triangles).
