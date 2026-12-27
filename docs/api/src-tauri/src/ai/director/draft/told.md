# src-tauri/src/ai/director/draft/told.rs

Which act of a plan made the block that an id stands for.

The id of a block that is gone is given to the next one: the AI removes the user's zoom `z0`, and its own first zoom is called `z0` again. An id alone therefore never says which block is meant, only an id at one place in the plan does.

## Told

```rust
pub struct Told { pub about: Vec<Option<usize>>, pub owner: HashMap<String, usize>, gone: HashSet<(usize, String)> }
```

- `about`: for each act the number of the act that made the block it is about, or nothing for a block of the user's.
- `owner`: the same for the ids as they are at the end.
- `gone`: what was undone by an explicit removal (`as_before`), as the act that made it and the id it had.

## as_before

```rust
fn as_before(acts: &[&Act], n: usize) -> bool
```

Whether a removal only undoes what made the block. It does for everything but a clip: a clip takes its video away, so the split that made it still counts (`video_that_went_with_a_clip_stays_away`). A clip that the one before it takes over again (`join`) is a split undone.

## Told::of

```rust
pub fn of(acts: &[&Act]) -> Told
```

Reads the acts in order once.

## Told::undone

```rust
pub fn undone(&self, acts: &[&Act]) -> HashSet<usize>
```

The acts of which nothing is left. An act stays as long as one of its blocks lives, or something else that was made from them does.

### Used by

- `plan.rs` (`settled`).
