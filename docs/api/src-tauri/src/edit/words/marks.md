# src-tauri/src/edit/words/marks.rs

Shapes drawn with the words: a bubble behind each line, a caret, a tick, a frame. Each belongs to a letter, a word, a line or the whole text and moves with it.

## Shape

```rust
pub enum Shape { Box, Ring, Line, Corners, Cross, Tick, Arrow, Wave, Scribble, Hand }
```

`corners` are the four corners of a frame, `scribble` a loop as if drawn by hand, `hand` the arrow of a mouse with its tip in the middle. Written in lower case.

## Mark

```rust
pub struct Mark { pub shape: Shape, pub by: By, pub who: Who, pub tones: Vec<String>, pub front: bool, pub holds: bool, pub shadow: f32, pub x: String, pub y: String, pub wide: String, pub high: String, pub turn: String, pub round: String, pub rim: String, pub part: String, pub alpha: String, pub tone: String }
```

One shape, drawn once for each part (`by`, `who`). Everything about its place and size is a formula in letter heights, seen from the middle of the part it belongs to. Without `wide` and `high` it is as large as the part, without `alpha` it is seen as much as its letters, without `tones` it has their colours.

- `front`: over the letters instead of behind them.
- `holds`: its letters are only seen inside it.
- `rim`: how thick its line is. A box or a ring without one is filled.
- `part`: how much of its line is drawn, 0 to 1.
- `tone`: where in `tones` its colour lies, 0 to 1.

## MARK

```rust
pub const MARK: [&str; 32]
```

The names its formulas know: those of `PLAY` without `pw`, `j` and `jn`, then `p`, how much of its letters is there, `w` and `h`, how large the part is right now, `rows`, how many of its lines have begun, `tip_x` and `tip_y`, where its last letter that is there ends, and `counted`, how far its numbers have counted.

## Mark::formulas

```rust
pub fn formulas(&self) -> [(&'static str, &str); 10]
```

INVARIANT: in the order of the numbers in `export/looks/ink/free/draw/marks/mod.rs`.
