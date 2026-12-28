# src-tauri/src/edit/ops/cues.rs

Moments of a drawing that wait for a word of the narration. After every edit they are set to when that word is said now, so a graphic stays right when a sentence is said again or moved.

## NEAR_MS

```rust
const NEAR_MS: u32 = 60;
```

A word that began this little before the drawing still counts.

## Film

```rust
struct Film {
    map: TimeMap,
    edges: Vec<Edge>,
    words: Vec<(u32, String)>,
}
```

What is said in the film, every word with its time on the clock of the finished film.

## Film::of

```rust
fn of(doc: &EditDoc) -> Self
```

Collects it.

## Film::span

```rust
fn span(&self, k: &Look) -> Option<(u32, u32)>
```

Where a drawing first stands in the film.

## Film::said

```rust
fn said(&self, (from, to): (u32, u32)) -> impl Iterator<Item = &(u32, String)>
```

The words said in a stretch.

## Film::at

```rust
fn at(&self, cue: &Cue, span: (u32, u32)) -> Option<f32>
```

The second of a drawing at which the words of a cue begin.

## waits

```rust
fn waits(art: &mut Art) -> bool
```

Whether a drawing has such a moment.

## settle

```rust
pub(crate) fn settle(doc: &mut EditDoc)
```

Sets them all. One whose word is gone stays where it was. A part that leaves sets off on its word.

## Unsaid

```rust
pub struct Unsaid {
    pub id: String,
    pub cue: String,
    pub said: String,
}
```

A moment that waits for something nobody says while its drawing stands, with what is said there.

## unsaid

```rust
pub fn unsaid(doc: &EditDoc) -> Vec<Unsaid>
```

All of them.
