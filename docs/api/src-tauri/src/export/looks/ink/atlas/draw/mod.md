# src-tauri/src/export/looks/ink/atlas/draw/mod.rs

Makes the atlas: finds a place for every letter and draws all of them, in parallel.

## scaled

Pictures at another size. See `scaled.md`.

## pack

```rust
fn pack(cells: &[Cell]) -> Option<(Vec<[u32; 2]>, u32)>
```

Rows of cells, the tall ones first. `None` when they do not fit.

## fitted

```rust
fn fitted(mut cells: Vec<Cell>) -> (Vec<Cell>, Vec<[u32; 2]>, u32)
```

The cells at the finest step at which all of them fit. When they do not, the largest ones get coarser first. A joined word that is wider than the atlas only gets coarser itself.

## laid

```rust
fn laid(drawn: &[Arc<Vec<u8>>], cells: &[Cell], at: &[[u32; 2]], high: u32, bytes: usize) -> Vec<u8>
```

Lays the drawn cells into one picture.

## cell

```rust
fn cell(c: &Cell) -> Vec<u8>
```

Draws one cell. A pictured letter is its picture scaled, or clear when the picture is no longer kept.

## Kept

```rust
struct Kept { .. }
```

Cells drawn not long ago, in a newer and an older half.

## HALF

```rust
const HALF: usize = 48 << 20;
```

The size of one half. When the newer one is fuller, it becomes the older and the old one is dropped.

## kept

```rust
fn kept(c: &Cell) -> Arc<Vec<u8>>
```

A drawn cell from the cache, or drawn now. Letters whose weight moves are new each frame while the others stay.

## places

```rust
fn places(cells: &[Cell], at: &[[u32; 2]]) -> Vec<Place>
```

Where the cells lie in the atlas, and which box around the baseline each of them covers.

## draw

```rust
pub fn draw(cells: &[Cell], keys: &[Key]) -> Sheet
```

The atlas for these cells. Emoji get a picture of their own.
