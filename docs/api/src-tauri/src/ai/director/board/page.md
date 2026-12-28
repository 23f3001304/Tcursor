# src-tauri/src/ai/director/board/page.rs

Lays a storyboard out on pages: every main frame with its notes, and beside it a small picture in blue that shows what travels on to the next frame and where to.

## WIDE

```rust
const WIDE: u32 = 1920;
```

How wide a page is. An AI is shown no larger picture.

## TALLEST_PAGE

```rust
const TALLEST_PAGE: f32 = 1900.0;
```

How high a page may get.

## LINES

```rust
const LINES: usize = 5;
```

Lines of writing below a frame.

## MOVES

```rust
const MOVES: Tone
```

The colour of everything that moves.

## moving

```rust
fn moving(wide: f32) -> Pencil
```

The blue pencil.

## sketch

```rust
fn sketch(paper: &mut Paper, f: &Frame, e: Edges, sheet: [f32; 2])
```

One main frame, from the back to the front, with the way of the camera as a blue box and four arrows.

## turn

```rust
fn turn(paper: &mut Paper, b: &Board, i: usize, e: Edges)
```

How frame `i` turns into the next: each thing that stays, dashed where it was and blue where it goes. "nothing" when none does.

## lines

```rust
fn lines(paper: &mut Paper, at: P, px: f32, wide: f32, most: usize, text: &str, tone: Tone) -> f32
```

A note in lines. The answer is where the next one begins.

## secs

```rust
fn secs(f: &Frame) -> String
```

The second of a frame, as it is said.

## Cells

```rust
struct Cells
```

How many frames stand side by side, how wide each cell is, and the sizes of its two pictures.

## cells

```rust
fn cells(sheet: [f32; 2]) -> Cells
```

The layout for a shape of the film: three side by side, four for an upright one.

## cell

```rust
fn cell(paper: &mut Paper, b: &Board, i: usize, at: P, c: &Cells)
```

A frame with everything that belongs to it.

## told

```rust
fn told(b: &Board) -> Vec<String>
```

The lines of the story that stand below the rule on top of a page.

## pages

```rust
pub fn pages(b: &Board) -> Vec<Picture>
```

The whole sketch, as many pages as it needs.

## alone

```rust
pub fn alone(b: &Board, i: usize, wide: u32) -> Picture
```

One frame alone, to be laid beside the finished picture.

## only_letters

```rust
pub fn only_letters(f: &Frame) -> bool
```

Whether nothing but words is in it.
