# src-tauri/src/export/looks/ink/art/draw/words/mod.rs

The words of a drawing and of its charts: which letters they have, where they stand and what they do at this moment.

## ink

Draws words that are laid out. See `ink.md`.

## mixed

Words in stars. See `mixed.md`.

## run

A cut that runs through the letters. See `run.md`.

## ring

Words around a circle. See `ring.md`.

## said

What a text says. See `said.md`.

## set

Where letters stand. See `set.md`.

## typing

Typed letters and the caret. See `typing.md`.

## face

The letters of a font and weight at a size. Large letters stand closer together.

## spaced

```rust
fn spaced(font: &str, weight: u16, space: f32) -> Style
```

The same letters with a given room between them. A typewriter keeps none.

## font

The font of a part: its own, else the drawing's, else the style's, else `rounded`.

## cut

```rust
pub fn cut(p: &Part, l: &Live) -> Face
```

The letters a part asks for at this moment. Without `weight` they have 650, and an italic or a hand has 400. Where a formula names `u`, this is the cut of the letter in the middle.

## laid

```rust
fn laid(p: &Part, l: &Live, k: f32) -> Laid
```

The words of a part, laid out. Stars mean something only when the part has a `star`, and then all words but the stars have one cut. Without it a formula with `u` gives every letter its own.

## write

```rust
pub fn write(pen: &mut Pen, w: &Line, at: [f32; 2], p: Paint, shade: f32)
```

`at` is the left, middle or right of the lines, after `side`, and the middle of their height. INVARIANT: the words are set as large as they are on the page, or their letters would be kept too coarse.

## long

```rust
pub fn long(p: &Part, l: &Live) -> f32
```

How wide the words of a part are where they rest.

## lower

```rust
fn lower(p: &Part, l: &Live, all: &Laid) -> f32
```

How far below `y` the middle of the lines is.

## room

```rust
pub fn room(p: &Part, l: &Live, at: Frame) -> Frame
```

The box that the words really take, with all lines that they were broken into.

## spread

```rust
pub fn spread(p: &Part, l: &Live, at: Frame) -> (Frame, f32)
```

The box around its lines where they really are, and how high its letters are.

## marked

```rust
fn marked(s: &Star, l: &Live, over: &Over) -> Option<(Paint, f32)>
```

The colour of the felt pen and how much of its way it has gone. It leaves with the last of the words.

## part

```rust
pub fn part(pen: &mut Pen, p: &Part, l: &Live, own: Paint, (moved, over): (&Moved, Over))
```

A `words` part. `side` is left when `w` is given, else middle. `y` is the middle of the text, or the top of its room when `h` is given. `over` is how far the part has come and what its words do one after the other.
