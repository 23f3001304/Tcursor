# src-tauri/src/export/looks/ink/free/draw/mod.rs

Draws one item: a whole text, or one word of it.

For each letter the four poses become one transform in space (`space.rs`). The letters are then drawn in layers: echoes first, then plates and marks behind them, trails, and the letters sorted by how far forward they are. A letter that stands well in front of or behind the page is drawn completely on its own; the others share one set of layers, so a rim or glow of one does not cover its neighbour.

## TALL

```rust
pub const TALL: f32 = 0.38;
```

Half the height of a letter from the middle of its line, in ems.

## TRAILS

```rust
const TRAILS: usize = 5;
```

Copies in a motion trail.

## TRAIL_SECS

```rust
const TRAIL_SECS: f32 = 0.04;
```

Time between trail copies.

## FAR_OUT

```rust
const FAR_OUT: f32 = 0.15;
```

How far in front or behind, in letter heights, a letter has to be drawn by itself.

## Item

```rust
pub struct Item<'a> {
    pub w: &'a Words,
    pub set: Set,
    pub score: Score<'a>,
    pub t: f32,
    pub run: f32,
    pub at: [f32; 2],
    pub base: Turn,
    pub shaded: f32,
}
```

One text or word in its place. `t` is seconds since it began, `run` since the block began, `at` its middle on the ground and `shaded` the strength of the letter shadow.

## Moment

```rust
struct Moment { .. }
```

All letters and their poses at one time, set anew where weight, width or room change.

## Ready

```rust
pub(super) struct Ready { .. }
```

One letter ready to draw: transform, clip, opacity, blur, boldness, dust, wrong signs, colour, how far forward it is and its solid.

## Item::moment

```rust
fn moment(&self, t: f32) -> Moment
```

The letters at time `t`.

## Item::letter

```rust
fn letter(&self, b: &Bit, i: usize, apart: f32) -> Frame
```

Where a letter rests on its path, with extra letter spacing.

## Item::hangs

```rust
fn hangs(&self, r: &Rest, b: &Bit, four: &Four, push: [f32; 3]) -> [Solid; 4]
```

The transforms of the word, line, whole text and the text's own place, each applied to the next.

## Item::ready

```rust
fn ready(&self, r: &Rest, i: usize, m: &Moment, push: [f32; 3]) -> Option<Ready>
```

Letter `i` for drawing. `None` when it is invisible or behind the eye. `push` moves the whole text, for echoes.

## Item::draw

```rust
pub fn draw(&self, pen: &mut Pen)
```

Draws echoes, plates, marks, trail and letters.

## Item::counted

```rust
pub(super) fn counted(&self) -> f32
```

How far the numbers that count are, 0 to 1.

## marks

Shapes that go with the words. See `marks/mod.md`.

## Item::echoes

```rust
fn echoes(&self, pen: &mut Pen, rest: &Rest, brush: &Brush)
```

The copies of the whole text, farthest first, each a little later in time.

## Item::moves

```rust
fn moves(&self, now: &[Ready], old: &Ready) -> bool
```

Whether a letter has moved enough to draw a trail. A still letter would only get thicker edges.

## Item::back

```rust
pub fn back(&self) -> bool
```

Whether the text is aligned to the right.
