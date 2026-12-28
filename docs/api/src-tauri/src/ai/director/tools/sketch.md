# src-tauri/src/ai/director/tools/sketch.rs

The tool `storyboard`. The AI draws its film as a sketch before it makes any of it, is told what is weak, and lays the sketch over the film at the end.

## PAIRS

```rust
const PAIRS: usize = 6;
```

Pairs of a sketch and its film picture that go into one picture.

## PAIR_WIDE

```rust
const PAIR_WIDE: u32 = 640;
```

How wide each of them is.

## STORYBOARD

```rust
pub const STORYBOARD: Tool
```

The tool and its fields: `story`, `rule`, `frames`, `out` and `beside`.

## change

```rust
fn change(w: &mut Workspace, a: &Args) -> Result<(), String>
```

Takes over what was sent. The first time all five lines of the story and a rule are needed.

## beside

```rust
fn beside(w: &mut Workspace) -> Result<Reply, String>
```

The sketch over the film, frame by frame. `at` counts in the finished film.

## drawn

```rust
fn drawn(w: &mut Workspace) -> Result<Reply, String>
```

The pages of the sketch and what is weak. The pages are kept for the user, and shown at once to whoever listens.

## storyboard

```rust
fn storyboard(w: &mut Workspace, a: &Args) -> Result<Reply, String>
```

Changes first, then the drawing. It counts as one look.
