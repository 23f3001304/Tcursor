# src-tauri/src/export/looks/ink/kit.rs

What the drawings of several looks share: fonts and sizes, the margins of the page, places at the top, in the middle and at the bottom, and small helpers for time.

## LONG

```rust
pub const LONG: f32 = 5.3;
```

How many seconds the stories of the word looks are written for.

## style

```rust
pub fn style(o: &Opts) -> Style
```

Big letters in the font the user chose, with the weight, spacing and line height that suit that font. The variable font is treated like the rounded one.

## plain

```rust
pub const fn plain(weight: u16, track: f32, leap: f32) -> Style
```

A style in the rounded font. `const`, so a look can keep its styles as constants.

## HEAD

```rust
pub const HEAD: Style = ..;
```

Headings inside a card or a list.

## BODY

```rust
pub const BODY: Style = ..;
```

Small text below a heading.

## wide

```rust
pub fn wide(&self) -> bool
```

Whether the page is clearly wider than high. Square and upright pages get narrower margins and stacked layouts.

## mid

```rust
pub fn mid(&self) -> [f32; 2]
```

The middle of the page.

## side

```rust
pub fn side(&self) -> f32
```

The empty space kept at the left and the right.

## inner

```rust
pub fn inner(&self) -> f32
```

How wide words may be: the page without both margins.

## room

```rust
pub fn room(&self, share: f32, rows: usize) -> Room
```

Room for big words: the inner width, a share of the height and a number of lines at most.

## stand

```rust
pub fn stand(&self, place: usize, high: f32) -> f32
```

Where the middle of something `high` stands for the setting `place`: 0 is the middle of the page, 1 the top, 2 the bottom. High things move inwards, so they never leave the page.

## real

```rust
pub fn real(c: &Clock) -> (f32, f32)
```

The seconds that pass at their natural speed, and how many more of them there are than the story needs. In a long block, things such as typing or changing words use the extra time instead of standing still.

## beat

```rust
pub fn beat(each: f32, n: usize, most: f32) -> f32
```

The time between two of `n` things that come one after the other. It gets shorter when there are many, so that all of them have come within `most` seconds.

## leave

```rust
pub fn leave(n: &Now, a: f32, b: f32) -> f32
```

1 until story second `a`, then down to 0 at `b`.

## rnd

```rust
pub fn rnd(i: usize, k: f32) -> f32
```

A number from 0 to 1 that looks random and is always the same for the same `i` and `k`. A frame must look the same every time it is drawn.

## soft

```rust
pub fn soft(n: &Now) -> State
```

The story of words that stand in the middle: the picture steps back, gets dark and soft. Words at the top or the bottom leave the picture as it is; `dusk` makes them readable.

## dusk

```rust
pub fn dusk(pen: &mut Pen, place: usize, high: f32, e: f32)
```

Darkens the picture towards the top or the bottom edge, so that light words stand out on any picture. Does nothing for words in the middle.

## clamped

```rust
pub fn clamped(t: f32, from: f32, long: f32) -> f32
```

How far a movement of `long` seconds that began at `from` has come, 0 to 1, at an even speed.

## said

```rust
pub fn said<'a>(n: &Now<'a>, key: &str) -> &'a str
```

The words of a setting without the spaces around them. Empty when the user cleared it.
