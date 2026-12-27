# src-tauri/src/export/looks/ink/free/mod.rs

Free text: the look `free-text`, whose whole appearance comes from a recipe (`edit::words::Words`). It works in four stages.

1. `set` turns the typed words into letters in lines around 0, 0.
2. `act` says where each letter is at a given time: steps from and to poses, waves and formulas.
3. `draw` turns those letters into quads from the letter atlas, layer by layer (shadow, glow, depth, rim, face, shine), with plates, shapes (`draw/marks`), trails and echoes.
4. `own` writes shader code for the parts of a recipe that are formulas: textures, bending and air. `ends` tells the story of the picture behind the text and hands the finishes to the shader.

A text lies on the picture or on the window. Sizes are in page units (the short side of the picture is 1080) or, on the window, units where its short side is 864.

## HIGH

```rust
const HIGH: f32 = 0.94;
```

The share of the page's height a text may take.

## WINDOW

```rust
const WINDOW: f32 = 864.0;
```

How many units the short side of the window counts as for a text on it.

## Ground

```rust
pub struct Ground {
    pub size: [f32; 2],
    pub base: Turn,
}
```

The sheet a text is set on, and the transform that puts it on the page.

## Ground::of

```rust
pub fn of(page: &Page, w: &Words, win: [f32; 2]) -> Ground
```

The page, or the window in the page as it stands, according to the text's `hold`.

## Ground::flat

```rust
pub fn flat(w: &Words, page: [f32; 2], win: [f32; 2]) -> Ground
```

The same size without a place on a picture, from sizes in any unit. For measuring.

## Ground::room

```rust
fn room(&self, w: &Words) -> [f32; 2]
```

The width and height the lines may fill. On a circle the width is the circumference of the largest ring that fits.

## Turnout

```rust
struct Turnout { .. }
```

One thing shown at a time (the whole text, one line or one word), with the part of the block it has.

## long

```rust
fn long(run: &[Run]) -> f32
```

The weight of a turnout when the block's time is shared: longer words get somewhat more, up to 14 letters.

## words

```rust
fn words(lines: &[Vec<Run>]) -> Vec<Vec<Run>>
```

Splits the lines into single words. Runs without a space between them stay one word.

## turnouts

```rust
fn turnouts(w: &Words, len: f32) -> Vec<Turnout>
```

The things that come one after the other according to `show`. Each one overlaps the next by a little so that one arrives while the other leaves. A circle text is joined into one line.

## items

```rust
pub fn items<'a>(w: &'a Words, ground: &Ground, run: f32, len: f32) -> Vec<Item<'a>>
```

The items to draw at time `run` of a block of `len` seconds, set and scored. When words come one by one all get the same size, so nothing jumps.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

Draws the free text of the frame. The pointer, the last click, the picture and the window are converted into each item's letter heights for formulas (`act::play::Hand`).
