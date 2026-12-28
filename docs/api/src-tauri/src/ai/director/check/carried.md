# src-tauri/src/ai/director/check/carried.rs

What goes on from one graphic into the next, as the AI is told about it.

## BARE

```rust
const BARE: usize = 2;
```

So many joints without anything that goes on are named.

## drawings

```rust
fn drawings(doc: &EditDoc) -> impl Iterator<Item = (&Look, &Art)>
```

The graphics of a draft that have a beginning and an end.

## lost

```rust
pub fn lost(doc: &EditDoc) -> Vec<String>
```

Parts that want to go on from something that is not there: the blocks do not touch, or the one before has no such part.

## nothing

```rust
pub fn nothing(doc: &EditDoc) -> Vec<String>
```

Graphics that fill the picture and follow each other without anything that goes on, in one line with their times. Hard cuts and joints under a change-over do not count.
