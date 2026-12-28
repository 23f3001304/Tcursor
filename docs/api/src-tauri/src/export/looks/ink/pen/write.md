# src-tauri/src/export/looks/ink/pen/write.rs

The letters of the pen.

## Shade

```rust
pub struct Shade {
    pub by: f32,
    pub down: f32,
    pub alpha: f32,
    pub tone: Rgb,
}
```

A soft shadow under letters: how far it spreads, how far down it lies, how dark it is and its colour.

## of

```rust
pub fn of(c: Rgb, k: f32) -> Shade
```

The shadow that keeps words of this colour readable on any picture: dark behind light words, a light glow behind dark ones.

## Emoji

```rust
pub enum Emoji {
    Own,
    Shape,
    Skip,
}
```

How an emoji is filled: with its own colours, in the colour of the words, or not at all. Its rims and shadows always take its shape. `through-the-letters` cuts the shape out; `metal` lays its shine over the picture.

## NEAR_PX

```rust
const NEAR_PX: f32 = 200.0;
```

Letters kept at this many pixels know a rim of `NEAR` ems around them and still have sharp corners.

## NEAR

```rust
const NEAR: f32 = 0.14;
```

That rim.

## set

```rust
pub fn set(&mut self, words: &str, style: Style, size: f32, room: Room, align: Align) -> Block
```

Sets words into a room and keeps all of their letters in the atlas, also those that are drawn later.

## lines

```rust
pub fn lines(
    &mut self,
    words: &str,
    style: Style,
    size: f32,
    wide: f32,
    align: Align,
) -> Block
```

Sets words at one size, in as many lines as it takes.

## adopt

```rust
pub fn adopt(&mut self, block: Block) -> Block
```

Takes over a block that was set without a pen, as a story does.

## know

```rust
pub fn know(&mut self, block: &Block)
```

Keeps the letters of a block at hand without taking it.

## stock_text

```rust
fn stock_text(&mut self, text: &Text, size: f32)
```

Keeps all letters and pieces of a text in the atlas.

## store

```rust
fn store(&mut self, glyph: Glyph, size: f32)
```

Keeps a letter at the size it is drawn at, and at the coarser ones that `far` needs.

## stock

```rust
pub fn stock(&mut self, letters: &str, style: Style, size: f32)
```

Letters that come later, so that the atlas is whole from the first frame on.

## stock_all

```rust
pub fn stock_all<'a>(&mut self, all: impl Iterator<Item = &'a str>, s: Style, size: f32)
```

The same for many pieces of text. Each letter is looked up once, so a long transcript costs little.

## px

```rust
fn px(&self, size: f32, far: f32) -> f32
```

The pixel size whose grain reaches at least `far` ems around the edge, never larger than the drawn size.

## keep

```rust
fn keep(&mut self, glyph: Glyph, px: f32, picture: bool) -> Key
```

Keeps a letter in the atlas, whether it is drawn at this moment or not. An emoji is kept as a picture and as a shape; `picture` says which of them the key is for. A whole picture has no outline, so no shape is kept for it.

## signs

```rust
fn signs(&mut self, b: &Block, on: Range<usize>, [x, y]: [f32; 2], e: Edge, p: Paint)
```

Draws the letters `on`. Letters that hang together are drawn as one piece when all of them are, so that no rim shows where they meet.

## sign

```rust
fn sign(&mut self, b: &Block, s: &Spot, whole: bool, [x, y]: [f32; 2], e: Edge, p: Paint)
```

Draws one letter, or the whole piece that starts with it.

## stamp

```rust
fn stamp(&mut self, g: Glyph, [x, y]: [f32; 2], size: f32, e: Edge, p: Paint)
```

Writes the quad of one glyph.

## sole

```rust
pub fn sole(&mut self, g: Glyph, size: f32, drop: f32, e: Edge, p: Paint)
```

One glyph in its own cut, its middle at x 0 and its baseline `drop` ems below 0.

## some

```rust
pub fn some(
    &mut self,
    b: &Block,
    on: Range<usize>,
    x: f32,
    y: f32,
    e: Edge,
    p: impl Into<Paint>,
)
```

Draws some letters of a block, with the block's anchor at x, y.

## seen

```rust
pub fn seen(&mut self, b: &Block, x: f32, y: f32, e: Edge, p: impl Into<Paint>)
```

Draws a block without the letters that lie beside the page.

## write

```rust
pub fn write(&mut self, b: &Block, x: f32, y: f32, p: impl Into<Paint>)
```

Draws a whole block.

## cast

```rust
pub fn cast(&mut self, b: &Block, on: Range<usize>, x: f32, y: f32, s: Shade)
```

Draws the shadow of some letters. Draw all shadows before all letters, or a shadow falls on the letter next to it.

## letter

```rust
pub fn letter(&mut self, b: &Block, on: &Range<usize>, e: Edge, p: impl Into<Paint>)
```

Letters that move as one (`Block::units`) with their own middle at 0, 0, to be turned and scaled.

## shade_letter

```rust
pub fn shade_letter(&mut self, b: &Block, on: &Range<usize>, s: Shade)
```

The shadow of such letters.

## glyph

```rust
pub fn glyph(&mut self, c: char, style: Style, size: f32, x: f32, y: f32, p: impl Into<Paint>)
```

Any sign, with its middle at x and the middle of its line at y. For signs that change every few frames.

## any

```rust
pub fn any(
    &mut self,
    c: char,
    style: Style,
    size: f32,
    [x, y]: [f32; 2],
    e: Edge,
    p: impl Into<Paint>,
)
```

Like `glyph`, with an edge of its own.
