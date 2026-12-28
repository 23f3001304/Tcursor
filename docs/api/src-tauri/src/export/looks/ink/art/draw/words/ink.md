# src-tauri/src/export/looks/ink/art/draw/words/ink.rs

Draws the words of a part that are laid out: all at once, letter after letter, or word after word.

## BLUR

```rust
pub const BLUR: f32 = 0.19;
```

How far from its edge a letter can be blurred, in ems.

## BLINKS

```rust
const BLINKS: f32 = 1.06;
```

The seconds from one blink of the caret to the next.

## Steps

```rust
pub struct Steps<'a> { pub live: &'a Live<'a>, pub over: Over<'a> }
```

Words that come and go one after the other, each `each` seconds later than the one before it.

## Steps::of

```rust
fn of(&self, nth: usize, words: usize, size: f32) -> Moved
```

How far one word has come. Without `far` it travels half the height of its letters.

## Dress

```rust
pub struct Dress<'a> { pub paint: Paint, pub shade: f32, pub star: Option<Paint>, pub mark: Option<(Paint, f32)>, pub typed: f32, pub caret: f32, pub t: f32, pub ring: f32, pub soft: f32, pub blurs: bool, pub size: f32, pub steps: Option<Steps<'a>> }
```

How the words look at this moment: their colour and shadow, the colour of words in stars, the felt pen with how much of its way it has gone, how much is typed, how much is seen of the caret, how large the circle is that they run around (0 is none), how blurred they are and whether they ever are.

## Dress::plain

```rust
pub fn plain(paint: Paint, shade: f32) -> Self
```

Words that just stand there.

## letters

```rust
fn letters(pen: &mut Pen, p: &Put, on: Range<usize>, soft: f32, paint: Paint, shade: f32)
```

Some letters with their shadow, sharp or blurred.

## marked

```rust
fn marked(pen: &mut Pen, all: &Laid, p: Paint, much: f32)
```

A felt pen that runs over the words in stars, line after line, always at the same pace.

## ink

```rust
pub fn ink(pen: &mut Pen, all: &Laid, at: [f32; 2], how: &Dress)
```

All of it at x, y. Letters that are ever blurred are kept in the atlas in a grain that knows enough around them, in every frame, so that the atlas is made once. While something is typed the caret stands still, else it blinks.
