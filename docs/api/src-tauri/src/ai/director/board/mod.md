# src-tauri/src/ai/director/board/mod.rs

The storyboard of a film: its main frames as a sketch, and what of each goes over into the next. The tool `storyboard` fills it, `page` draws it and `notes` says what is weak about it.

## MOST_FRAMES

```rust
pub const MOST_FRAMES: usize = 24;
```

The most main frames of one film.

## MOST_THINGS

```rust
const MOST_THINGS: usize = 20;
```

The most things in one frame.

## MOST_LETTERS

```rust
const MOST_LETTERS: usize = 170;
```

The most letters of one line about a frame.

## OUTSIDE

```rust
const OUTSIDE: f32 = 4.0;
```

How far outside of the sheet a thing may begin or end, in sheets.

## Of

```rust
pub enum Of
```

What a thing is made of in the film: `Letters`, `Photo`, `Footage`, `Body` (3D), `Data`, `Interface`, `Light`, `Line` or `Shape`.

## Deep

```rust
pub enum Deep
```

How near a thing is: `Back`, `Middle` (the usual) or `Front`.

## Thing

```rust
pub struct Thing
```

One thing of a frame. `at` is left, top, width and height on the sheet. The same `id` in the next frame is the same thing. `d` is an outline as an SVG path, fitted into `at`.

## Frame

```rust
pub struct Frame
```

A main frame: the second at which it stands, what one sees, its light, what the camera does and where it goes (`to`), its things, and how it turns into the next one (`next`, and `becomes` for a thing that turns into another).

## Board

```rust
pub struct Board
```

The rule of the film, the shape of its sheet and its frames in the order of their times.

## sheet_of

```rust
pub fn sheet_of(aspect: &str, source: (u32, u32)) -> [f32; 2]
```

The sheet for a shape of the video, about 1600 units on its longer side. `source` is the size of the recorded screen.

## schema

```rust
pub fn schema() -> Value
```

What an AI is told a frame looks like.

## Frame::wrong

```rust
fn wrong(&self, sheet: [f32; 2]) -> Option<String>
```

Why this frame cannot be drawn, or `None`.

## Frame::thing

```rust
pub fn thing(&self, id: &str) -> Option<&Thing>
```

A thing by its id.

## Board::put

```rust
pub fn put(&mut self, new: Vec<Frame>, out: &[String]) -> Result<(), String>
```

Adds frames, or puts them in the place of those with the same id, and throws away the ones in `out`. With an error nothing has changed.

## Board::over

```rust
pub fn over(&self, i: usize) -> Vec<(&Thing, &Thing)>
```

The things of frame `i` that are still there in the next one, each with what it is then.
