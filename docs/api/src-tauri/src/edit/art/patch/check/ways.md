# src-tauri/src/edit/art/patch/check/ways.rs

Whether the moves of a part make sense together. Whether the drawing before has the part that is named is a matter of the film, see `ai/director/check/carried.rs`.

## all_of_it

```rust
pub fn all_of_it(art: &Art) -> Result<(), String>
```

A whole drawing cannot carry on, only its parts can.

## ways

```rust
pub fn ways(p: &Part) -> Result<(), String>
```

`part` belongs to `carry`; it names a part or `@screen`; and a part can leave with `carry` only into the recording.
