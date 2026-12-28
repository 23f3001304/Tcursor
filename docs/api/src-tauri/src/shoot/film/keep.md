# src-tauri/src/shoot/film/keep.rs

Writes the files beside the film.

## STEPS_FILE

```rust
pub const STEPS_FILE: &str = "shoot.json";
```

The file with the steps and when they happened.

## Mark

```rust
pub struct Mark { pub start_ms: u32, pub end_ms: u32, pub did: String, pub at: Option<[f32; 4]>, pub click_ms: Option<u32> }
```

One step in the finished recording: when, what, and where in parts of the picture.

## Taken

```rust
pub struct Taken { pub events: Vec<MouseEvent>, pub typing: Vec<u32>, pub cursor: Vec<(u32, CursorType)>, pub marks: Vec<Mark> }
```

All the hand did while the film ran.

## Taken::touch

```rust
pub fn touch(&mut self, t: u32, at: [f32; 2], how: Touch)
```

Notes the pointer.

## Taken::shape

```rust
pub fn shape(&mut self, t: u32, shape: CursorType)
```

Notes the shape of the pointer when it is another one.

## keep

```rust
pub fn keep(paths: &ProjectPaths, taken: Taken, size: (u32, u32), frames: u64) -> Result<(), String>
```

Writes pointer, typing, times, settings and steps. The pointer is not in the film, so the settings say that the editor draws it.
