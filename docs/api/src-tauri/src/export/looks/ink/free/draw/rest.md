# src-tauri/src/export/looks/ink/free/draw/rest.rs

The frames at rest of words, lines and the whole text, around which their poses turn. A letter counts with the room it takes in its line, so the box of a line closes up with it.

## Rest

```rust
pub struct Rest {
    pub words: Vec<(Frame, f32)>,
    pub lines: Vec<(Frame, f32)>,
    pub all: (Frame, f32),
}
```

Each frame with the letter height that its distances are measured in.

## Item::frame

```rust
pub(super) fn frame(&self, [x0, y0, x1, y1]: [f32; 4]) -> Frame
```

The frame of a straight box, moved onto the path.

## Item::around

```rust
pub(super) fn around<'b>(&self, bits: impl Iterator<Item = &'b Bit>) -> Option<([f32; 4], f32)>
```

The box around some letters and the size of the largest. `None` for no letters.

## Item::rest

```rust
pub(super) fn rest(&self, m: &Moment) -> Rest
```

The frames for the letters of this moment.
