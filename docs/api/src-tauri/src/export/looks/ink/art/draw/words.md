# src-tauri/src/export/looks/ink/art/draw/words.rs

The words of a drawing and of its charts. Braces in a text are filled for every frame:

- `{name}`, `{note}`: the copy's row.
- `{0>128}`: a number counting from 0 to 128. It is written with the digits of whichever side has more, at most 4.
- `{formula}` and `{formula:digits}`: any formula, such as `{v * grow:0}`. Without digits, none for a whole number and one else.

## ROWS

The most lines a text is broken into.

## number

```rust
pub fn number(v: f32, digits: usize) -> String
```

A number with a comma for every thousand, such as `12,345.7`. A value that rounds to zero has no minus.

## digits

The digits after the point of a written number, at most 4.

## said

```rust
pub fn said(text: &str, l: &Live) -> String
```

A text with its braces filled. A brace that is not closed stays as written.

## counted

How far a number has counted, eased out.

## face

The letters of a font and weight at a size. Large letters stand closer together.

## spaced

```rust
pub fn spaced(font: &str, weight: u16, space: f32) -> Style
```

The same letters with a given room between them. A typewriter keeps none.

## font

The font of a part: its own, else the drawing's, else the style's, else `rounded`.

## Line

```rust
pub struct Line<'a> { pub text: &'a str, pub style: Style, pub size: f32, pub side: Side, pub wide: Option<f32>, pub high: Option<f32> }
```

Words with the room they have, in the units of the drawing. Without `high` they take what they need.

## write

```rust
pub fn write(pen: &mut Pen, w: &Line, [x, y]: [f32; 2], p: Paint, shade: f32)
```

`x` is the left, middle or right of the lines, after `side`, and `y` the middle of their height. Text that does not fit breaks into more lines first and gets smaller only then, and all its lines share one size. The words are set as large as they are on the page, or their letters would be kept too coarse.

## wide

How wide words are at a size.

## part

```rust
pub fn part(pen: &mut Pen, p: &Part, l: &Live, paint: Paint, shade: f32)
```

A `words` part. The weight is 650 unless set. `side` is left when `w` is given, else middle. `y` is the middle of the line, or the top of the room when `h` is given.
