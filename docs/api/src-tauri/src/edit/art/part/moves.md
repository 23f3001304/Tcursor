# src-tauri/src/edit/art/part/moves.rs

How a part, or a whole drawing, comes in or leaves.

## How

```rust
pub enum How {
    None,
    Fade,
    Up,
    Down,
    Left,
    Right,
    Grow,
    Pop,
    Draw,
    Wipe,
    Rise,
    Spin,
    Flip,
    Soft,
    Type,
    Carry,
}
```

Written in lower case, `fade` by default. `up`, `down`, `left`, `right` name the direction it moves on its way in. `draw` draws its lines, raises its bars and counts its numbers. `wipe` uncovers it from the left to the right. `rise` brings it out of its lower edge. `soft` lets words come out of a blur. `type` types a text letter after letter and deletes it from the end when it leaves; anything else is there from its first moment on.

`carry` lets it go on from the place that a part of the drawing before had at its end, or from the recorded window (`export/looks/ink/art/carry/mod.md`).

`draw` hides nothing by itself. Lines, icons, chart marks and counting numbers follow it, but a filled shape without a line, words and pictures are seen from the start.

## Move

```rust
pub struct Move {
    pub how: How,
    pub part: String,
    pub at: When,
    pub secs: f32,
    pub ease: Option<Ease>,
    pub each: f32,
    pub far: Option<f32>,
}
```

- `part`: for `carry`, the part of the drawing before it goes on from, or `@screen`. Without it that is the one with the same id.
- `at`: when it sets off, in seconds: after the start for `come`, before the end for `go`. It may be a word of the narration (`edit/art/when.md`).
- `secs`: how long it takes, 0.5 by default.
- `ease`: the curve. Without it, one that fits `how` (`export/looks/ink/art/live.md`).
- `each`: with a value above 0 the parts of a group, the words of a text or the copies of a part, follow one another by so many seconds. On the whole drawing its parts follow one another.
- `far`: how far it travels, in units, 60 by default.

## Move::tidy

```rust
pub fn tidy(&mut self)
```

`at` stays within 0 to 600 s, `secs` within 0 to 60 and `each` within 0 to 10. A value that is not finite becomes 0.
