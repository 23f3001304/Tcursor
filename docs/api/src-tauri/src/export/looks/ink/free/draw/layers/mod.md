# src-tauri/src/export/looks/ink/free/draw/layers/mod.rs

The pen work for the letters of one item: which sign is drawn, its paint, edge and texture.

## WRONG

```rust
const WRONG: &str = ..;
```

The signs shown in place of a letter that is scrambled.

## DIGITS

```rust
const DIGITS: &str = "0123456789.,-";
```

The signs a counting number can show.

## RIM

```rust
const RIM: f32 = 0.12;
```

Share of the letter height for a rim setting of 1.

## BOLD

```rust
const BOLD: f32 = 0.045;
```

Share of the letter height for boldness 1.

## BLUR

```rust
const BLUR: f32 = 0.2;
```

Share of the letter height for blur 1.

## Brush

```rust
pub struct Brush<'a> { .. }
```

What is the same for all letters of an item: colours, word boxes and how far counting numbers have got.

## Brush::of

```rust
pub fn of(it: &'a Item<'a>, pen: &mut Pen) -> Brush<'a>
```

Prepares the brush and puts every sign that will ever be shown into the atlas, in every frame, so the atlas is made once. Only letters whose weight or width move are new each time. Numbers count by `Item::counted`.

## Brush::hollow

```rust
fn hollow(&self, b: &Bit) -> bool
```

Whether a letter is drawn as an outline only.

## Brush::stamp

```rust
fn stamp(&self, pen: &mut Pen, r: &Ready, e: Edge, p: Paint)
```

Draws the letter around 0, 0, or the digit of a counting number, or a random sign while `wrong` is on. Wrong signs change about 18 times a second.

## Brush::with

```rust
fn with(&self, pen: &mut Pen, r: &Ready, draw: impl FnOnce(&mut Pen))
```

Draws with the letter's transform, clip, opacity and dust.

## Brush::field

```rust
fn field(&self, b: &Bit, o: Over) -> [f32; 4]
```

The box a colour or texture is laid over: the letter, its word, its line or the whole text.

## Brush::stuff

```rust
fn stuff(&self, r: &Ready, only_holes: bool) -> [[f32; 4]; 2]
```

The texture data for the quad. With `only_holes`, used for layers under the face, only textures with `cover` (holes) apply.

## Brush::paint

```rust
fn paint(&self, r: &Ready) -> Paint
```

The colours of the letter, with a pose's own colour mixed in, dimmed when it is turned away.

## Brush::line

```rust
fn line(&self, r: &Ready) -> Edge
```

The outline of a hollow letter.

## Brush::edge

```rust
fn edge(&self, r: &Ready) -> Edge
```

The face of a letter with its boldness and blur, or the outline when hollow.

## Brush::ghost

```rust
pub fn ghost(&self, pen: &mut Pen, r: &Ready, near: f32)
```

A faint copy for a trail.

## Brush::echo

```rust
pub fn echo(&self, pen: &mut Pen, r: &Ready, much: f32, hollow: bool)
```

A copy for an echo.
