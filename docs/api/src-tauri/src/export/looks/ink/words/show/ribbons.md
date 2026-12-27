# src-tauri/src/export/looks/ink/words/show/ribbons.rs

`ribbons`: two bands with running words cross the picture.

## Band

```rust
struct Band<'a> {
    way: f32,
    tone: Rgb,
    words: &'a Block,
    shown: f32,
    y: f32,
}
```

One band: its direction, colour, words, how much of it shows and how far beside the middle it lies.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

Both bands. When one of the two texts is empty, the other one runs on both.

## draw

```rust
fn draw(pen: &mut Pen, b: &Band, high: f32, turn: f32, run: f32, s: Style)
```

One band. It is long enough to cross a page of any shape, and only the letters that lie on the page are drawn.
